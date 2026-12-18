import type { ExhaustParts, SoundProfile } from '$lib/types/api';

export interface ExhaustSynthParams {
	parts: ExhaustParts;
	dbKiller: boolean;
	engineCc: number;
	material: string;
}

export interface ExhaustTelemetry {
	running: boolean;
	rpm: number;
	idleRpm: number;
	redlineRpm: number;
	rpmNormalized: number;
	throttle: number;
	liveDb: number;
	isLimiter: boolean;
	isOverrun: boolean;
}

export interface AcousticProfileAnalysis {
	bassPct: number;
	midPunchPct: number;
	highCrispPct: number;
	idleDb: number;
	cruiseDb: number;
	peakDb: number;
	streetFriendly: boolean;
	matchedProfile: SoundProfile;
	summaryId: string;
	summaryEn: string;
}

function clamp(v: number, min: number, max: number): number {
	return Math.max(min, Math.min(max, v));
}

export function analyzeExhaustAcoustics(
	parts: ExhaustParts,
	dbKiller: boolean,
	engineCc: number
): AcousticProfileAnalysis {
	const scope = parts.scope ?? 'full_assembly';
	const ccFactor = clamp((engineCc - 100) / 150, 0, 1.1);

	let bass = 54 + ccFactor * 14;
	let mid = 56 + ccFactor * 10;
	let crisp = 34;
	let cruiseDb = 85 + Math.round(ccFactor * 3);

	// Silencer length & volume shape Helmholtz resonance
	if (parts.silencer_length_cm >= 34) {
		bass += 22;
		crisp -= 10;
		cruiseDb -= 3;
	} else if (parts.silencer_length_cm <= 23) {
		bass -= 18;
		mid += 6;
		crisp += 26;
		cruiseDb += 5;
	} else {
		bass += 6;
		mid += 12;
	}

	if (parts.silencer_shape === 'oval') {
		bass += 8;
		mid += 6;
	} else if (parts.silencer_shape === 'hexagonal') {
		bass += 10;
		mid += 8;
		crisp += 4;
	}

	// Internal perforated core (sarangan)
	if (parts.baffle_type === 'sarangan_full') {
		bass += 12;
		crisp -= 12;
		cruiseDb -= 2;
	} else if (parts.baffle_type === 'sarteng') {
		mid += 18;
		crisp += 14;
		cruiseDb += 3;
	} else {
		bass -= 14;
		mid += 8;
		crisp += 38;
		cruiseDb += 8;
	}

	// Header flow & wall resonance
	if (scope !== 'silencer_only') {
		if (parts.header_type === 'pie_cut_tig') {
			mid += 8;
			crisp += 12;
			cruiseDb += 2;
		} else if (parts.header_type === 'bending_standard') {
			bass += 4;
			mid += 5;
		}
	}

	// End-cap exit geometry
	if (parts.end_cap_type === 'copy_cms' || parts.end_cap_type === 'moncong_jenong') {
		bass += 5;
		mid += 6;
		crisp -= 4;
	} else if (parts.end_cap_type === 'slash_cut' || parts.end_cap_type === 'flat_cnc') {
		crisp += 10;
		cruiseDb += 1;
	} else if (parts.end_cap_type === 'carbon_tip') {
		bass += 6;
		crisp -= 2;
	}

	// Removable dB killer
	if (dbKiller) {
		bass += 4;
		crisp -= 14;
		cruiseDb -= 4;
	} else {
		crisp += 14;
		cruiseDb += 3;
	}

	const bassPct = Math.round(clamp(bass, 18, 98));
	const midPunchPct = Math.round(clamp(mid, 24, 98));
	const highCrispPct = Math.round(clamp(crisp, 14, 98));
	const normCruiseDb = Math.round(clamp(cruiseDb, 79, 102));
	const idleDb = Math.max(72, normCruiseDb - 8);
	const peakDb = Math.min(109, normCruiseDb + 9);
	const streetFriendly = normCruiseDb <= 91 && parts.baffle_type !== 'bor_boran';

	let matchedProfile: SoundProfile = 'bass_padat';
	let summaryId = 'Bass padat berisi di putaran menengah, tarikan responsif.';
	let summaryEn = 'Punchy mid-range bass with crisp throttle response.';

	if (highCrispPct >= 72 || parts.baffle_type === 'bor_boran') {
		matchedProfile = 'garing_racing';
		summaryId = 'Garing tajam menyalak di RPM atas dengan letupan lepas gas.';
		summaryEn = 'Aggressive high-RPM metallic bark with overrun crackle pops.';
	} else if (bassPct >= 76 && highCrispPct <= 42) {
		matchedProfile = 'bass_adem';
		summaryId = 'Bass bulat adem dan ramah harian tanpa pecah di RPM atas.';
		summaryEn = 'Deep, smooth street-friendly bass without harsh top-end rasp.';
	} else if (bassPct >= 78 && midPunchPct >= 76) {
		matchedProfile = 'bass_padat';
		summaryId = 'Bass dalam berwibawa ala big-bore dengan artikulasi pulsa tegas.';
		summaryEn = 'Deep authoritative big-bore resonance with distinct pulse definition.';
	}

	return {
		bassPct,
		midPunchPct,
		highCrispPct,
		idleDb,
		cruiseDb: normCruiseDb,
		peakDb,
		streetFriendly,
		matchedProfile,
		summaryId,
		summaryEn
	};
}

function buildWaveshaperCurve(drive: number): Float32Array<ArrayBuffer> {
	const n = 2048;
	const curve = new Float32Array(new ArrayBuffer(n * 4));
	for (let i = 0; i < n; i++) {
		const x = (i * 2) / (n - 1) - 1;
		// Asymmetric pressure steepening models hot exhaust shockwave compression
		const pos = Math.tanh(x * drive * 1.18);
		const neg = Math.tanh(x * drive * 0.82);
		curve[i] = x >= 0 ? pos : neg;
	}
	return curve;
}

function buildCanisterImpulse(
	ctx: AudioContext,
	parts: ExhaustParts,
	material: string
): AudioBuffer {
	const sr = ctx.sampleRate;
	const lengthSec = 0.085;
	const len = Math.max(256, Math.floor(sr * lengthSec));
	const buf = ctx.createBuffer(2, len, sr);

	const barrelM = clamp(parts.silencer_length_cm, 18, 45) * 0.01;
	// Speed of sound in warm exhaust canister (~430 m/s) -> axial standing modes
	const axialHz = 430 / (2 * barrelM);
	const wallHz = material === 'titanium' ? 2350 : 1780;
	const carbonDamp =
		parts.silencer_finish === 'carbon_look' || parts.end_cap_type === 'carbon_tip' ? 0.45 : 1.0;
	const decayRate =
		parts.baffle_type === 'sarangan_full'
			? 68
			: parts.baffle_type === 'sarteng'
				? 52
				: 38;

	let seed = 1337;
	const nextRand = () => {
		seed = (seed * 16807) % 2147483647;
		return (seed / 2147483647) * 2 - 1;
	};

	for (let ch = 0; ch < 2; ch++) {
		const data = buf.getChannelData(ch);
		data[0] = 0.72;
		const stereoDetune = ch === 0 ? 1.0 : 1.014;
		for (let i = 1; i < len; i++) {
			const t = i / sr;
			const env = Math.exp(-t * decayRate);
			const axial = Math.cos(2 * Math.PI * axialHz * stereoDetune * t) * 0.28;
			const axial2 = Math.sin(2 * Math.PI * axialHz * 2.03 * t) * 0.14;
			const wallRing =
				Math.sin(2 * Math.PI * wallHz * stereoDetune * t) *
				Math.exp(-t * 95) *
				0.11 *
				carbonDamp;
			const earlyDiff = nextRand() * 0.22;
			data[i] = (axial + axial2 + wallRing + earlyDiff) * env;
		}
	}
	return buf;
}

interface InternalEngineState {
	rpm: number;
	idleRpm: number;
	redlineRpm: number;
	userThrottle: number;
	smoothedThrottle: number;
	blipEnv: number;
	crankPhase: number;
	lopePhase: number;
	startFlare: number;
	limiterCutTimer: number;
	isLimiter: boolean;
	overrunIntensity: number;
	popCooldown: number;
	// Cylinder blowdown state (supports primary + twin secondary cylinder)
	blowEnv1: number;
	blowPhase1: number;
	blowAmp1: number;
	blowEnv2: number;
	blowPhase2: number;
	blowAmp2: number;
	popEnv: number;
	popFreq: number;
	noiseLp: number;
	subLp: number;
	// Pipe waveguide circular delay buffer
	delayBuf: Float32Array;
	delayIdx: number;
	delaySamples: number;
	pipeFeedback: number;
	// Acoustic character scalars
	isTwin: boolean;
	freeFlow: number;
	turbulenceMix: number;
	blowDecay: number;
	portFreqHz: number;
	overrunPopProb: number;
}

export class MotorcycleExhaustSynth {
	private ctx: AudioContext | null = null;
	private processor: ScriptProcessorNode | null = null;
	private shaper: WaveShaperNode | null = null;
	private chestFilter: BiquadFilterNode | null = null;
	private throatFilter: BiquadFilterNode | null = null;
	private mufflerLp: BiquadFilterNode | null = null;
	private convolver: ConvolverNode | null = null;
	private dryGain: GainNode | null = null;
	private wetGain: GainNode | null = null;
	private masterGain: GainNode | null = null;
	private compressor: DynamicsCompressorNode | null = null;
	private rafId = 0;
	private running = false;
	private lastImpulseKey = '';

	private params: ExhaustSynthParams;
	private onTelemetry?: (t: ExhaustTelemetry) => void;
	private st: InternalEngineState;

	constructor(initial: ExhaustSynthParams, onTelemetry?: (t: ExhaustTelemetry) => void) {
		this.params = initial;
		this.onTelemetry = onTelemetry;
		this.st = {
			rpm: 0,
			idleRpm: 1520,
			redlineRpm: 9400,
			userThrottle: 0,
			smoothedThrottle: 0,
			blipEnv: 0,
			crankPhase: 0,
			lopePhase: 0,
			startFlare: 0,
			limiterCutTimer: 0,
			isLimiter: false,
			overrunIntensity: 0,
			popCooldown: 0,
			blowEnv1: 0,
			blowPhase1: 0,
			blowAmp1: 1,
			blowEnv2: 0,
			blowPhase2: 0,
			blowAmp2: 1,
			popEnv: 0,
			popFreq: 420,
			noiseLp: 0,
			subLp: 0,
			delayBuf: new Float32Array(512),
			delayIdx: 0,
			delaySamples: 140,
			pipeFeedback: -0.34,
			isTwin: false,
			freeFlow: 0.4,
			turbulenceMix: 0.35,
			blowDecay: 110,
			portFreqHz: 145,
			overrunPopProb: 0.25
		};
	}

	public isRunning(): boolean {
		return this.running;
	}

	public start(): void {
		if (this.running) {
			if (this.ctx?.state === 'suspended') {
				void this.ctx.resume();
			}
			return;
		}

		const AudioCtor =
			window.AudioContext ||
			(window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
		if (!AudioCtor) return;

		const ctx = new AudioCtor();
		this.ctx = ctx;
		if (ctx.state === 'suspended') {
			void ctx.resume();
		}

		// ponytail: ScriptProcessorNode dipakai agar jalan identik di HTTP non-TLS Coolify maupun HTTPS tanpa blokir SecureContext/CSP | trigger: saat seluruh deployment terkunci HTTPS penuh + static worklet
		const proc = ctx.createScriptProcessor(1024, 0, 1);
		this.processor = proc;

		const shaper = ctx.createWaveShaper();
		shaper.oversample = '2x';
		this.shaper = shaper;

		const chestFilter = ctx.createBiquadFilter();
		chestFilter.type = 'peaking';
		this.chestFilter = chestFilter;

		const throatFilter = ctx.createBiquadFilter();
		throatFilter.type = 'peaking';
		this.throatFilter = throatFilter;

		const mufflerLp = ctx.createBiquadFilter();
		mufflerLp.type = 'lowpass';
		this.mufflerLp = mufflerLp;

		const convolver = ctx.createConvolver();
		this.convolver = convolver;

		const dryGain = ctx.createGain();
		this.dryGain = dryGain;

		const wetGain = ctx.createGain();
		this.wetGain = wetGain;

		const compressor = ctx.createDynamicsCompressor();
		compressor.threshold.value = -10;
		compressor.knee.value = 12;
		compressor.ratio.value = 6;
		compressor.attack.value = 0.003;
		compressor.release.value = 0.09;
		this.compressor = compressor;

		const masterGain = ctx.createGain();
		masterGain.gain.setValueAtTime(0.0001, ctx.currentTime);
		masterGain.gain.linearRampToValueAtTime(0.52, ctx.currentTime + 0.07);
		this.masterGain = masterGain;

		// Graph: Combustion/Waveguide -> Shaper -> Chest Bass -> Throat Mid -> Convolver Split -> Muffler Lowpass -> Limiter
		proc.connect(shaper);
		shaper.connect(chestFilter);
		chestFilter.connect(throatFilter);

		throatFilter.connect(dryGain);
		throatFilter.connect(convolver);
		convolver.connect(wetGain);

		dryGain.connect(mufflerLp);
		wetGain.connect(mufflerLp);
		mufflerLp.connect(compressor);
		compressor.connect(masterGain);
		masterGain.connect(ctx.destination);

		// Reset engine ignition flare (starter bark -> settle to idle)
		this.st.delayBuf.fill(0);
		this.st.rpm = 950;
		this.st.startFlare = 0.44;
		this.st.crankPhase = 0;
		this.st.overrunIntensity = 0;
		this.lastImpulseKey = '';
		this.applyAcousticParams(this.params);

		proc.onaudioprocess = (ev) => {
			const out = ev.outputBuffer.getChannelData(0);
			this.renderBlock(out, ctx.sampleRate);
		};

		this.running = true;
		this.tickTelemetry();
	}

	public stop(): void {
		this.running = false;
		if (this.rafId) {
			cancelAnimationFrame(this.rafId);
			this.rafId = 0;
		}
		if (this.processor) {
			this.processor.onaudioprocess = null;
			this.processor.disconnect();
			this.processor = null;
		}
		const currentCtx = this.ctx;
		this.ctx = null;
		this.shaper = null;
		this.chestFilter = null;
		this.throatFilter = null;
		this.mufflerLp = null;
		this.convolver = null;
		this.dryGain = null;
		this.wetGain = null;
		this.compressor = null;
		this.masterGain = null;
		if (currentCtx) {
			void currentCtx.close();
		}
		this.st.rpm = 0;
		this.st.userThrottle = 0;
		this.st.smoothedThrottle = 0;
		this.st.isLimiter = false;
		this.st.overrunIntensity = 0;
		this.emitTelemetry();
	}

	public setThrottle(value: number): void {
		const clamped = clamp(value, 0, 1);
		if (clamped > 0.01 && !this.running) {
			this.start();
		}
		this.st.userThrottle = clamped;
	}

	public blip(strength = 0.78): void {
		if (!this.running) {
			this.start();
		}
		this.st.blipEnv = Math.max(this.st.blipEnv, clamp(strength, 0.35, 1));
	}

	public updateParams(next: ExhaustSynthParams): void {
		this.params = next;
		if (this.running && this.ctx) {
			this.applyAcousticParams(next);
		}
	}

	private applyAcousticParams(p: ExhaustSynthParams): void {
		const ctx = this.ctx;
		if (!ctx) return;

		const { parts, dbKiller, engineCc, material } = p;
		const scope = parts.scope ?? 'full_assembly';
		const isBor = parts.baffle_type === 'bor_boran';
		const isSarteng = parts.baffle_type === 'sarteng';
		const ccNorm = clamp((engineCc - 110) / 140, 0, 1);

		this.st.isTwin = engineCc >= 240;
		this.st.idleRpm = isBor ? 1680 : isSarteng ? 1560 : 1480;
		this.st.redlineRpm =
			parts.tier === 'full_system_racing' || engineCc >= 155 ? 10200 : 9200;

		const lengthNorm = clamp((parts.silencer_length_cm - 22) / 13, 0, 1); // 0 = 22cm shorty, 1 = 35cm long
		const freeFlow =
			(isBor ? 0.88 : isSarteng ? 0.56 : 0.28) +
			(dbKiller ? -0.14 : 0.14) +
			(parts.header_type === 'pie_cut_tig' ? 0.1 : 0);
		this.st.freeFlow = clamp(freeFlow, 0.12, 1.0);

		this.st.blowDecay = isBor ? 175 : isSarteng ? 128 : 88;
		this.st.portFreqHz = (isBor ? 182 : isSarteng ? 142 : 108) - ccNorm * 18;
		this.st.turbulenceMix = (isBor ? 0.62 : isSarteng ? 0.42 : 0.25) * (dbKiller ? 0.78 : 1.08);
		this.st.overrunPopProb =
			(isBor ? 0.88 : isSarteng ? 0.46 : 0.16) * (dbKiller ? 0.55 : 1.0);

		// Header pipe delay length in samples (standing wave reflection)
		const pipeDelayMs =
			scope === 'silencer_only' || parts.header_type === 'slip_on'
				? 2.2
				: parts.header_type === 'pie_cut_tig'
					? 3.7
					: 4.3;
		this.st.delaySamples = clamp(
			Math.floor((pipeDelayMs * 0.001) * ctx.sampleRate),
			32,
			this.st.delayBuf.length - 4
		);
		this.st.pipeFeedback = parts.header_type === 'pie_cut_tig' ? -0.42 : -0.31;

		if (this.shaper) {
			const drive = (isBor ? 3.8 : isSarteng ? 2.45 : 1.55) * (dbKiller ? 0.85 : 1.12);
			this.shaper.curve = buildWaveshaperCurve(drive);
		}

		const now = ctx.currentTime;
		if (this.chestFilter) {
			const shapeHzOffset =
				parts.silencer_shape === 'hexagonal' ? -8 : parts.silencer_shape === 'oval' ? -5 : 0;
			const chestHz = 138 - lengthNorm * 46 - ccNorm * 14 + shapeHzOffset;
			const chestGain = 6.5 + lengthNorm * 4.5 + ccNorm * 2.0 - (isBor ? 2.5 : 0);
			this.chestFilter.frequency.setTargetAtTime(clamp(chestHz, 72, 165), now, 0.03);
			this.chestFilter.Q.setTargetAtTime(1.25, now, 0.03);
			this.chestFilter.gain.setTargetAtTime(chestGain, now, 0.03);
		}

		if (this.throatFilter) {
			const isCmsOrJenong =
				parts.end_cap_type === 'copy_cms' || parts.end_cap_type === 'moncong_jenong';
			const throatHz = isBor ? 1050 : isCmsOrJenong ? 340 : isSarteng ? 440 : 260;
			const throatGain = isBor ? 6.8 : isSarteng ? 5.2 : 3.4;
			this.throatFilter.frequency.setTargetAtTime(throatHz, now, 0.03);
			this.throatFilter.Q.setTargetAtTime(isBor ? 1.5 : 1.15, now, 0.03);
			this.throatFilter.gain.setTargetAtTime(throatGain, now, 0.03);
		}

		if (this.dryGain && this.wetGain) {
			this.dryGain.gain.setTargetAtTime(0.66, now, 0.03);
			this.wetGain.gain.setTargetAtTime(isBor ? 0.52 : 0.42, now, 0.03);
		}

		if (this.masterGain) {
			const targetVol = (dbKiller ? 0.44 : 0.58) * (isBor ? 1.06 : 0.96);
			this.masterGain.gain.setTargetAtTime(targetVol, now, 0.04);
		}

		// Rebuild canister impulse response only when physical shell traits change
		const impulseKey = `${parts.silencer_length_cm}:${parts.silencer_shape}:${parts.baffle_type}:${parts.silencer_finish}:${parts.end_cap_type}:${material}`;
		if (this.convolver && impulseKey !== this.lastImpulseKey) {
			this.convolver.buffer = buildCanisterImpulse(ctx, parts, material);
			this.lastImpulseKey = impulseKey;
		}
	}

	private renderBlock(out: Float32Array, sr: number): void {
		const dt = 1 / sr;
		const st = this.st;
		const delayLen = st.delayBuf.length;

		for (let i = 0; i < out.length; i++) {
			// Decay starter flare & quick blip boost
			if (st.startFlare > 0.001) {
				st.startFlare *= 1 - dt * 3.8;
			} else {
				st.startFlare = 0;
			}
			if (st.blipEnv > 0.001) {
				st.blipEnv *= 1 - dt * 5.2;
			} else {
				st.blipEnv = 0;
			}

			const effectiveThrottle = clamp(
				Math.max(st.userThrottle, st.blipEnv, st.startFlare),
				0,
				1
			);
			st.smoothedThrottle += (effectiveThrottle - st.smoothedThrottle) * Math.min(1, dt * 28);

			// Natural idle lope (governor & AFR micro-hunting)
			st.lopePhase += dt * 2 * Math.PI;
			const lopeRpm =
				(Math.sin(st.lopePhase * 2.1) * 28 + Math.sin(st.lopePhase * 5.3) * 19) *
				(1 - st.smoothedThrottle * 0.85);

			const targetRpm =
				st.idleRpm +
				lopeRpm +
				Math.pow(st.smoothedThrottle, 0.82) * (st.redlineRpm - st.idleRpm + 260);

			const prevRpm = st.rpm;
			if (targetRpm > st.rpm) {
				const accelRate = (2.6 + st.freeFlow * 2.1) * (0.55 + st.smoothedThrottle * 0.85);
				st.rpm += (targetRpm - st.rpm) * Math.min(1, dt * accelRate);
			} else {
				// Engine-braking flywheel decay
				const decelRate = 1.65 + st.freeFlow * 0.65;
				st.rpm += (targetRpm - st.rpm) * Math.min(1, dt * decelRate);
			}

			// Fuel-cut rev limiter bounce at wide-open throttle
			if (st.rpm >= st.redlineRpm && st.smoothedThrottle > 0.86) {
				st.limiterCutTimer = 0.056;
				st.isLimiter = true;
			}
			if (st.limiterCutTimer > 0) {
				st.limiterCutTimer -= dt;
				st.rpm -= dt * 4200;
			} else if (st.rpm < st.redlineRpm - 260) {
				st.isLimiter = false;
			}

			// Detect throttle-chop deceleration overrun (blebek / nembak lepas gas)
			const rpmDropPerSec = (prevRpm - st.rpm) / dt;
			if (st.smoothedThrottle < 0.09 && st.rpm > 3100 && rpmDropPerSec > 900) {
				st.overrunIntensity = clamp(st.overrunIntensity + dt * 4.5, 0, 1);
			} else {
				st.overrunIntensity *= 1 - dt * 3.5;
			}

			if (st.popCooldown > 0) st.popCooldown -= dt;

			// Advance 4-stroke crank phase (1 cycle = 2 crank revolutions -> RPM / 120 Hz)
			const prevPhase = st.crankPhase;
			const cycleHz = Math.max(8, st.rpm / 120);
			st.crankPhase += cycleHz * dt;

			// Primary cylinder firing at phase wrap 1.0 -> 0.0
			if (st.crankPhase >= 1) {
				st.crankPhase -= 1;
				if (st.limiterCutTimer <= 0) {
					const load = 0.3 + st.smoothedThrottle * 0.7;
					const stochastic = 0.91 + Math.random() * 0.18;
					// During closed-throttle high-RPM decel, occasional lean misfires create realistic burble
					const decelMute = st.overrunIntensity > 0.25 && Math.random() < 0.38 ? 0.32 : 1.0;
					st.blowEnv1 = 1.0;
					st.blowPhase1 = 0;
					st.blowAmp1 = load * stochastic * decelMute;
				}

				// Trigger unburned-fuel exhaust overrun pop / crackle in hot pipe
				if (
					st.overrunIntensity > 0.22 &&
					st.popCooldown <= 0 &&
					Math.random() < st.overrunPopProb * st.overrunIntensity * 0.42
				) {
					st.popEnv = 0.65 + Math.random() * 0.55;
					st.popFreq = 260 + Math.random() * 340;
					st.popCooldown = 0.055 + Math.random() * 0.085;
				}
			}

			// Secondary cylinder for >=240cc twin-cylinder engines (270-deg crossplane offset = 0.375 cycle)
			if (st.isTwin && prevPhase < 0.375 && st.crankPhase >= 0.375 && st.limiterCutTimer <= 0) {
				const load = 0.3 + st.smoothedThrottle * 0.7;
				st.blowEnv2 = 1.0;
				st.blowPhase2 = 0;
				st.blowAmp2 = load * (0.91 + Math.random() * 0.18);
			}

			const white = Math.random() * 2 - 1;
			st.noiseLp += (white - st.noiseLp) * 0.36;

			const rpmNorm = clamp((st.rpm - st.idleRpm) / (st.redlineRpm - st.idleRpm), 0, 1);
			const dynamicDecay = st.blowDecay * (1 + rpmNorm * 1.45);
			const portPitch = st.portFreqHz * (1 + rpmNorm * 0.55);

			// Primary cylinder asymmetric blowdown shock + gas jet turbulence
			let cylSignal = 0;
			if (st.blowEnv1 > 0.0005) {
				st.blowPhase1 += dt;
				const attack = Math.min(1, st.blowPhase1 * 950);
				const wave =
					Math.sin(2 * Math.PI * portPitch * st.blowPhase1) * 0.68 +
					Math.sin(4 * Math.PI * portPitch * st.blowPhase1 + 0.4) * 0.32;
				const jetNoise = st.noiseLp * st.turbulenceMix * (0.6 + st.smoothedThrottle * 0.7);
				cylSignal += attack * st.blowEnv1 * st.blowAmp1 * (wave + jetNoise);
				st.blowEnv1 *= 1 - Math.min(0.25, dynamicDecay * dt);
			}

			if (st.isTwin && st.blowEnv2 > 0.0005) {
				st.blowPhase2 += dt;
				const attack = Math.min(1, st.blowPhase2 * 950);
				const wave =
					Math.sin(2 * Math.PI * portPitch * 1.03 * st.blowPhase2) * 0.68 +
					Math.sin(4 * Math.PI * portPitch * 1.03 * st.blowPhase2 + 0.4) * 0.32;
				const jetNoise = st.noiseLp * st.turbulenceMix * (0.6 + st.smoothedThrottle * 0.7);
				cylSignal += attack * st.blowEnv2 * st.blowAmp2 * (wave + jetNoise) * 0.92;
				st.blowEnv2 *= 1 - Math.min(0.25, dynamicDecay * dt);
			}

			// Overrun backfire / burble pop shockwave
			if (st.popEnv > 0.001) {
				const popWave =
					(Math.sin(2 * Math.PI * st.popFreq * st.popEnv) * 0.55 + white * 0.75) * st.popEnv;
				cylSignal += popWave * (0.55 + st.freeFlow * 0.65);
				st.popEnv *= 1 - Math.min(0.3, 145 * dt);
			}

			// Crankcase / intake primary revolution thrum (adds realistic mechanical weight at idle)
			const crankThrum = Math.sin(4 * Math.PI * st.crankPhase) * (0.11 + rpmNorm * 0.06);
			st.subLp += (crankThrum - st.subLp) * 0.12;

			// Header pipe waveguide delay & open-end inverted acoustic reflection
			const readIdx = (st.delayIdx - st.delaySamples + delayLen) % delayLen;
			const delayed = st.delayBuf[readIdx];
			const pipeNode = cylSignal + delayed * st.pipeFeedback;
			st.delayBuf[st.delayIdx] = clamp(pipeNode, -1.8, 1.8);
			st.delayIdx = (st.delayIdx + 1) % delayLen;

			out[i] = (pipeNode * 0.82 + delayed * 0.34 + st.subLp) * 0.68;
		}

		// Dynamically open glasswool lowpass cutoff with RPM & throttle gas velocity
		if (this.mufflerLp && this.ctx) {
			const { parts, dbKiller } = this.params;
			const isBor = parts.baffle_type === 'bor_boran';
			const isSarteng = parts.baffle_type === 'sarteng';
			const rpmNorm = clamp((st.rpm - st.idleRpm) / (st.redlineRpm - st.idleRpm), 0, 1);

			const baseCutoff = isBor ? 1450 : isSarteng ? 520 : 280;
			const topCutoff = isBor ? 4200 : isSarteng ? 1750 : 820;
			const dbScale = dbKiller ? 0.72 : 1.15;
			const dynamicHz =
				(baseCutoff + (topCutoff - baseCutoff) * clamp(rpmNorm * 0.7 + st.smoothedThrottle * 0.45, 0, 1)) *
				dbScale;

			this.mufflerLp.frequency.setTargetAtTime(
				clamp(dynamicHz, 210, 5200),
				this.ctx.currentTime,
				0.025
			);
			this.mufflerLp.Q.setTargetAtTime(isBor ? 1.15 : 0.82, this.ctx.currentTime, 0.025);
		}
	}

	private emitTelemetry(): void {
		if (!this.onTelemetry) return;
		const st = this.st;
		const acoustics = analyzeExhaustAcoustics(
			this.params.parts,
			this.params.dbKiller,
			this.params.engineCc
		);
		const rpmNorm = this.running
			? clamp((st.rpm - st.idleRpm) / Math.max(1, st.redlineRpm - st.idleRpm), 0, 1)
			: 0;
		const liveDb = this.running
			? Math.round(
					acoustics.idleDb +
						(acoustics.peakDb - acoustics.idleDb) *
							clamp(rpmNorm * 0.75 + st.smoothedThrottle * 0.25, 0, 1)
				)
			: 0;

		this.onTelemetry({
			running: this.running,
			rpm: this.running ? Math.round(st.rpm) : 0,
			idleRpm: st.idleRpm,
			redlineRpm: st.redlineRpm,
			rpmNormalized: rpmNorm,
			throttle: this.running ? st.smoothedThrottle : 0,
			liveDb,
			isLimiter: this.running && st.isLimiter,
			isOverrun: this.running && st.overrunIntensity > 0.28
		});
	}

	private tickTelemetry = (): void => {
		if (!this.running) return;
		this.emitTelemetry();
		this.rafId = requestAnimationFrame(this.tickTelemetry);
	};
}
