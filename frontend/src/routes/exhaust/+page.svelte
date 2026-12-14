<script lang="ts">
	import { onMount } from 'svelte';
	import ExhaustStage3D, { type ExhaustCameraPreset } from '$lib/components/ExhaustStage3D.svelte';
	import { EXHAUST_TEMPLATE_ID, fetchPricingEstimate } from '$lib/api';
	import { preferences } from '$lib/state/preferences.svelte';
	import {
		calcExhaustAddonIdr,
		exhaustTierBasePriceIdr,
		formatIdr,
		tierDiscountPct,
		type BaffleType,
		type BracketType,
		type EndCapType,
		type ExhaustBrief,
		type ExhaustFinish,
		type ExhaustParts,
		type ExhaustTier,
		type HeaderType,
		type HeatShieldType,
		type PackagingType,
		type PriceEstimateResponse,
		type SilencerShape,
		type SoundProfile
	} from '$lib/types/api';

	const DRAFT_KEY = 'maker-id:exhaust-draft:v2';
	const BRANDING_FEE_PER_UNIT = 20_000;
	const WOOD_CRATING_IDR = 35_000;

	interface BikePreset {
		id: string;
		label: string;
		brand: string;
		model: string;
		cc: number;
		inletMm: number;
		bracket: BracketType;
	}

	const bikePresets: BikePreset[] = [
		{
			id: 'vario160',
			label: 'Vario 125/150/160',
			brand: 'Honda',
			model: 'Vario 160',
			cc: 160,
			inletMm: 38,
			bracket: 'matic_arm'
		},
		{
			id: 'beat',
			label: 'Beat / Scoopy',
			brand: 'Honda',
			model: 'BeAT Deluxe',
			cc: 110,
			inletMm: 38,
			bracket: 'matic_arm'
		},
		{
			id: 'nmax',
			label: 'NMAX 155',
			brand: 'Yamaha',
			model: 'NMAX 155',
			cc: 155,
			inletMm: 38,
			bracket: 'welded_tab'
		},
		{
			id: 'aerox',
			label: 'Aerox 155',
			brand: 'Yamaha',
			model: 'Aerox 155',
			cc: 155,
			inletMm: 38,
			bracket: 'welded_tab'
		},
		{
			id: 'pcx',
			label: 'PCX 160',
			brand: 'Honda',
			model: 'PCX 160',
			cc: 160,
			inletMm: 38,
			bracket: 'welded_tab'
		},
		{
			id: 'mio',
			label: 'Mio Series',
			brand: 'Yamaha',
			model: 'Mio M3',
			cc: 125,
			inletMm: 38,
			bracket: 'matic_arm'
		},
		{
			id: 'sport',
			label: 'Sport 150-250cc',
			brand: 'Yamaha',
			model: 'R15 / MT-15',
			cc: 155,
			inletMm: 50,
			bracket: 'strap_clamp'
		}
	];

	let exhaustTier = $state<ExhaustTier>('standar_racing');
	let selectedBikePreset = $state('vario160');

	let vehicleBrand = $state('Honda');
	let vehicleModel = $state('Vario 160');
	let vehicleYear = $state(2024);
	let engineCc = $state(160);
	let inletMm = $state(38);
	let material = $state('stainless_304');
	let soundProfile = $state<SoundProfile>('bass_adem');
	let dbKiller = $state(true);
	let exhaustUsage = $state('daily_street');
	let qty = $state(1);
	let packagingType = $state<PackagingType>('plain');
	let engravingText = $state('MAKER.ID');
	let notes = $state('');

	let unifiedFinish = $state(false);
	let globalFinish = $state<ExhaustFinish>('black_matte');

	let headerType = $state<HeaderType>('bending_standard');
	let headerFinish = $state<ExhaustFinish>('silver_metallic');
	let silencerShape = $state<SilencerShape>('round');
	let silencerLengthCm = $state(28);
	let silencerFinish = $state<ExhaustFinish>('black_matte');
	let endCapType = $state<EndCapType>('copy_cms');
	let endCapFinish = $state<ExhaustFinish>('silver_metallic');
	let baffleType = $state<BaffleType>('sarangan_full');
	let heatShield = $state<HeatShieldType>('silver_metallic');
	let bracketType = $state<BracketType>('matic_arm');

	let cameraPreset = $state<ExhaustCameraPreset>('side');
	let activeTab = $state<'parts' | 'sound' | 'specs'>('parts');
	let draftSavedAt = $state('');
	let isPlayingAudio = $state(false);
	let stageRef = $state<{
		captureSnapshot: () => string | null;
		focusPreset: (preset: ExhaustCameraPreset) => void;
	} | null>(null);
	let summaryDialog: HTMLDialogElement | undefined = $state();
	let capturedSnapshot = $state<string | null>(null);
	let serverEstimate = $state<PriceEstimateResponse | null>(null);
	let estimateStatus = $state<'idle' | 'loading' | 'verified' | 'local' | 'error'>('idle');
	let estimateError = $state('');
	let estimateAbort: AbortController | null = null;
	let audioCtx: AudioContext | null = null;
	let audioStopTimer: ReturnType<typeof setTimeout> | null = null;
	let draftLoaded = false;

	let isEn = $derived(preferences.lang === 'en');

	const finishOptions: {
		id: ExhaustFinish;
		labelId: string;
		labelEn: string;
		swatch: string;
		allowOnHeader: boolean;
	}[] = [
		{
			id: 'silver_metallic',
			labelId: 'Silver metalik',
			labelEn: 'Silver metallic',
			swatch: 'linear-gradient(135deg, #e2e5ea 0%, #9ca3af 55%, #d6dae0 100%)',
			allowOnHeader: true
		},
		{
			id: 'black_matte',
			labelId: 'Hitam doff',
			labelEn: 'Matte black',
			swatch: '#24272c',
			allowOnHeader: true
		},
		{
			id: 'black_gloss',
			labelId: 'Hitam glossy',
			labelEn: 'Gloss black',
			swatch: 'linear-gradient(135deg, #3c424d 0%, #111317 60%, #2a2f38 100%)',
			allowOnHeader: true
		},
		{
			id: 'titanium_burn',
			labelId: 'Titanium burn',
			labelEn: 'Titanium burn',
			swatch: 'linear-gradient(135deg, #3b6fd8 0%, #8652b8 45%, #d09b52 100%)',
			allowOnHeader: true
		},
		{
			id: 'carbon_look',
			labelId: 'Carbon look',
			labelEn: 'Carbon look',
			swatch: 'repeating-linear-gradient(45deg, #252930 0 4px, #121418 4px 8px)',
			allowOnHeader: false
		}
	];

	let parts = $derived<ExhaustParts>({
		tier: exhaustTier,
		header_type: headerType,
		header_finish:
			unifiedFinish && globalFinish !== 'carbon_look' ? globalFinish : headerFinish,
		silencer_shape: silencerShape,
		silencer_length_cm: silencerLengthCm,
		silencer_finish: unifiedFinish ? globalFinish : silencerFinish,
		end_cap_type: endCapType,
		end_cap_finish: unifiedFinish ? globalFinish : endCapFinish,
		baffle_type: baffleType,
		heat_shield: heatShield,
		bracket_type: bracketType
	});

	let hasEngraving = $derived(engravingText.trim().length > 0);
	let basePriceIdr = $derived(exhaustTierBasePriceIdr(exhaustTier));
	let addonIdr = $derived(calcExhaustAddonIdr(parts, hasEngraving));
	let unitPriceIdr = $derived(basePriceIdr + addonIdr);

	function applyTierPreset(next: ExhaustTier) {
		exhaustTier = next;
		if (next === 'standar_racing') {
			headerType = 'bending_standard';
			headerFinish = 'silver_metallic';
			silencerShape = 'round';
			silencerLengthCm = 28;
			silencerFinish = 'black_matte';
			endCapType = 'copy_cms';
			endCapFinish = 'silver_metallic';
			heatShield = 'silver_metallic';
			baffleType = 'sarangan_full';
			soundProfile = 'bass_adem';
			inletMm = 38;
			if (selectedBikePreset === 'sport') {
				applyBikePreset('vario160');
			}
		} else {
			headerType = 'pie_cut_tig';
			headerFinish = 'silver_metallic';
			silencerShape = 'oval';
			silencerLengthCm = 28;
			silencerFinish = 'black_matte';
			endCapType = 'slash_cut';
			endCapFinish = 'silver_metallic';
			heatShield = 'none';
			baffleType = 'sarteng';
			soundProfile = 'bass_padat';
			inletMm = 50;
			bracketType = 'strap_clamp';
		}
	}

	function applyBikePreset(id: string) {
		selectedBikePreset = id;
		const found = bikePresets.find((b) => b.id === id);
		if (!found) return;
		vehicleBrand = found.brand;
		vehicleModel = found.model;
		engineCc = found.cc;
		inletMm = exhaustTier === 'full_system_racing' ? 50 : found.inletMm;
		bracketType = found.bracket;
	}
	let safeQty = $derived(Math.max(1, Math.floor(qty || 1)));
	let discountPct = $derived(tierDiscountPct(safeQty));
	let subtotalIdr = $derived(Math.floor((unitPriceIdr * safeQty * (100 - discountPct)) / 100));
	let packagingFeeIdr = $derived(
		packagingType === 'custom_branded' ? BRANDING_FEE_PER_UNIT * safeQty : 0
	);
	let estimatedTotalIdr = $derived(subtotalIdr + packagingFeeIdr + WOOD_CRATING_IDR);

	let briefPayload = $derived<ExhaustBrief>({
		vehicle_brand: vehicleBrand.trim(),
		vehicle_model: vehicleModel.trim(),
		vehicle_year: vehicleYear,
		engine_cc: engineCc,
		system_type: headerType === 'slip_on' ? 'slip_on' : 'full_system',
		material,
		inlet_mm: inletMm,
		sound_profile: soundProfile,
		db_killer: dbKiller,
		exhaust_usage: exhaustUsage,
		parts,
		engraving_text: hasEngraving ? engravingText.trim() : undefined,
		notes: notes.trim() || undefined
	});

	function selectSoundProfile(next: SoundProfile) {
		soundProfile = next;
		if (next === 'bass_adem') {
			baffleType = 'sarangan_full';
			silencerLengthCm = 35;
			dbKiller = true;
			exhaustUsage = 'daily_street';
		} else if (next === 'bass_padat') {
			baffleType = 'sarteng';
			silencerLengthCm = 28;
			dbKiller = true;
			exhaustUsage = 'daily_street';
		} else {
			baffleType = 'bor_boran';
			silencerLengthCm = 22;
			dbKiller = false;
			exhaustUsage = 'track_competition';
		}
	}

	function selectBaffleType(next: BaffleType) {
		baffleType = next;
		if (next === 'sarangan_full') {
			soundProfile = 'bass_adem';
		} else if (next === 'sarteng') {
			soundProfile = 'bass_padat';
		} else {
			soundProfile = 'garing_racing';
		}
	}

	function stopAudioPreview() {
		if (audioStopTimer) {
			clearTimeout(audioStopTimer);
			audioStopTimer = null;
		}
		if (audioCtx) {
			void audioCtx.close();
			audioCtx = null;
		}
		isPlayingAudio = false;
	}

	function makeExhaustClipCurve(drive: number): Float32Array<ArrayBuffer> {
		const samples = 1024;
		const curve = new Float32Array(new ArrayBuffer(samples * 4));
		for (let i = 0; i < samples; i++) {
			const x = (i * 2) / samples - 1;
			curve[i] = Math.tanh(x * drive);
		}
		return curve;
	}

	function playSoundCharacter() {
		if (isPlayingAudio) {
			stopAudioPreview();
			return;
		}
		const AudioCtor =
			window.AudioContext ||
			(window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
		if (!AudioCtor) return;

		const ctx = new AudioCtor();
		audioCtx = ctx;
		isPlayingAudio = true;

		const now = ctx.currentTime + 0.03;
		const duration = 2.6;
		const isGaring = soundProfile === 'garing_racing' || baffleType === 'bor_boran';
		const isPadat = !isGaring && (soundProfile === 'bass_padat' || baffleType === 'sarteng');

		// Shared noise buffer for exhaust gas turbulence & metallic canister crackle
		const noiseLen = Math.floor(ctx.sampleRate * 0.6);
		const noiseBuffer = ctx.createBuffer(1, noiseLen, ctx.sampleRate);
		const noiseData = noiseBuffer.getChannelData(0);
		for (let i = 0; i < noiseLen; i++) {
			noiseData[i] = Math.random() * 2 - 1;
		}

		// Muffler acoustic chain: waveshaper saturation -> canister tone filter -> master limiter
		const shaper = ctx.createWaveShaper();
		shaper.curve = makeExhaustClipCurve(isGaring ? 4.4 : isPadat ? 2.6 : 1.5);
		shaper.oversample = '2x';

		const mufflerLowpass = ctx.createBiquadFilter();
		mufflerLowpass.type = 'lowpass';
		mufflerLowpass.frequency.setValueAtTime(
			isGaring ? (dbKiller ? 1850 : 2850) : isPadat ? (dbKiller ? 520 : 780) : dbKiller ? 230 : 330,
			now
		);
		mufflerLowpass.Q.setValueAtTime(isGaring ? 1.1 : 0.85, now);

		const bodyPeak = ctx.createBiquadFilter();
		bodyPeak.type = 'peaking';
		bodyPeak.frequency.setValueAtTime(isGaring ? 920 : isPadat ? 240 : 105, now);
		bodyPeak.Q.setValueAtTime(isGaring ? 1.6 : 1.2, now);
		bodyPeak.gain.setValueAtTime(isGaring ? 6.5 : isPadat ? 5.0 : 4.5, now);

		const masterGain = ctx.createGain();
		masterGain.gain.setValueAtTime(0.001, now);
		masterGain.gain.linearRampToValueAtTime(dbKiller ? 0.34 : 0.44, now + 0.06);
		masterGain.gain.setValueAtTime(dbKiller ? 0.34 : 0.44, now + duration - 0.16);
		masterGain.gain.exponentialRampToValueAtTime(0.001, now + duration);

		shaper.connect(bodyPeak);
		bodyPeak.connect(mufflerLowpass);
		mufflerLowpass.connect(masterGain);
		masterGain.connect(ctx.destination);

		// Realistic 4-stroke single-cylinder RPM trajectory: idle -> blip 1 -> drop -> blip 2 -> decel
		const peakRpm1 = isGaring ? 7000 : isPadat ? 5600 : 4500;
		const peakRpm2 = isGaring ? 8200 : isPadat ? 6400 : 5100;
		const idleRpm = isGaring ? 1750 : 1500;

		const rpmAt = (t: number): number => {
			if (t < 0.4) return idleRpm;
			if (t < 0.72) {
				const u = (t - 0.4) / 0.32;
				return idleRpm + (peakRpm1 - idleRpm) * Math.sin(u * Math.PI * 0.5);
			}
			if (t < 1.12) {
				const u = (t - 0.72) / 0.4;
				return peakRpm1 - (peakRpm1 - (idleRpm + 750)) * u;
			}
			if (t < 1.54) {
				const u = (t - 1.12) / 0.42;
				return idleRpm + 750 + (peakRpm2 - (idleRpm + 750)) * Math.sin(u * Math.PI * 0.5);
			}
			const u = Math.min(1, (t - 1.54) / 0.95);
			return peakRpm2 * Math.pow(idleRpm / peakRpm2, u);
		};

		const scheduleStroke = (time: number, rpm: number, isDecelPop = false) => {
			const norm = Math.max(0, Math.min(1, (rpm - idleRpm) / (peakRpm2 - idleRpm)));
			const strokeMs = isGaring ? 0.024 : isPadat ? 0.036 : 0.052;
			const jitter = 0.94 + Math.random() * 0.12;

			// 1. Short percussive cylinder combustion thump (drops fast, never sustains like a siren)
			const thump = ctx.createOscillator();
			const thumpGain = ctx.createGain();
			thump.type = isGaring ? 'triangle' : 'sine';
			const startHz = (isGaring ? 165 : isPadat ? 132 : 102) * (1 + norm * 0.35) * jitter;
			const endHz = (isGaring ? 64 : isPadat ? 48 : 38) * jitter;
			thump.frequency.setValueAtTime(startHz, time);
			thump.frequency.exponentialRampToValueAtTime(endHz, time + strokeMs);

			const thumpVol = (isDecelPop ? 0.42 : isGaring ? 0.36 : isPadat ? 0.56 : 0.68) * (0.72 + norm * 0.45);
			thumpGain.gain.setValueAtTime(0.001, time);
			thumpGain.gain.linearRampToValueAtTime(thumpVol, time + 0.003);
			thumpGain.gain.exponentialRampToValueAtTime(0.001, time + strokeMs + 0.012);

			thump.connect(thumpGain);
			thumpGain.connect(shaper);
			thump.start(time);
			thump.stop(time + strokeMs + 0.016);

			// 2. Exhaust gas blast & metallic bark burst (gives authentic crisp "braaap / engker" crunch)
			const blast = ctx.createBufferSource();
			blast.buffer = noiseBuffer;
			const blastFilter = ctx.createBiquadFilter();
			blastFilter.type = 'bandpass';
			const centerHz = isDecelPop
				? 680 * jitter
				: (isGaring ? 980 + norm * 650 : isPadat ? 340 + norm * 240 : 150 + norm * 90) * jitter;
			blastFilter.frequency.setValueAtTime(centerHz, time);
			blastFilter.Q.setValueAtTime(isGaring ? 1.45 : isPadat ? 1.0 : 0.8, time);

			const blastGain = ctx.createGain();
			const blastDur = isDecelPop ? 0.042 : isGaring ? 0.022 : isPadat ? 0.032 : 0.044;
			const blastVol =
				(isDecelPop ? 0.65 : isGaring ? 0.62 : isPadat ? 0.38 : 0.22) * (0.65 + norm * 0.55);
			blastGain.gain.setValueAtTime(0.001, time);
			blastGain.gain.linearRampToValueAtTime(blastVol, time + 0.002);
			blastGain.gain.exponentialRampToValueAtTime(0.001, time + blastDur);

			blast.connect(blastFilter);
			blastFilter.connect(blastGain);
			blastGain.connect(shaper);
			const offset = Math.random() * 0.45;
			blast.start(time, offset, blastDur + 0.01);
		};

		// Integrate 4-stroke firing cadence (1 firing event every 2 crankshaft revolutions = RPM / 120 Hz)
		let phase = 0;
		const dt = 0.002;
		for (let t = 0; t < duration - 0.08; t += dt) {
			const rpm = rpmAt(t);
			const firingHz = rpm / 120;
			phase += firingHz * dt;
			if (phase >= 1) {
				phase -= 1;
				scheduleStroke(now + t, rpm, false);
			}
		}

		// Authentic exhaust decel burble / crackle pops for garing / bor-boran
		if (isGaring) {
			for (const popOffset of [1.74, 1.89, 2.02, 2.18]) {
				scheduleStroke(now + popOffset, 2600, true);
			}
		}

		audioStopTimer = setTimeout(() => {
			stopAudioPreview();
		}, duration * 1000 + 120);
	}

	function resetDraft() {
		exhaustTier = 'standar_racing';
		selectedBikePreset = 'vario160';
		vehicleBrand = 'Honda';
		vehicleModel = 'Vario 160';
		vehicleYear = 2024;
		engineCc = 160;
		inletMm = 38;
		material = 'stainless_304';
		soundProfile = 'bass_adem';
		dbKiller = true;
		exhaustUsage = 'daily_street';
		qty = 1;
		packagingType = 'plain';
		engravingText = 'MAKER.ID';
		notes = '';
		unifiedFinish = false;
		globalFinish = 'black_matte';
		headerType = 'bending_standard';
		headerFinish = 'silver_metallic';
		silencerShape = 'round';
		silencerLengthCm = 28;
		silencerFinish = 'black_matte';
		endCapType = 'copy_cms';
		endCapFinish = 'silver_metallic';
		baffleType = 'sarangan_full';
		heatShield = 'silver_metallic';
		bracketType = 'matic_arm';
		cameraPreset = 'side';
		try {
			localStorage.removeItem(DRAFT_KEY);
		} catch {
			// Ignore storage denial in restricted contexts
		}
		draftSavedAt = '';
	}

	function openSummary() {
		capturedSnapshot = stageRef?.captureSnapshot() ?? null;
		summaryDialog?.showModal();

		estimateAbort?.abort();
		estimateAbort = new AbortController();
		serverEstimate = null;
		estimateError = '';
		estimateStatus = 'loading';

		void fetchPricingEstimate(
			{
				template_id: EXHAUST_TEMPLATE_ID,
				qty: safeQty,
				packaging_type: packagingType,
				requires_wood_crating: true,
				exhaust_parts: parts,
				has_engraving: hasEngraving
			},
			estimateAbort.signal
		)
			.then((res) => {
				if (!res) {
					estimateStatus = 'local';
					return;
				}
				serverEstimate = res;
				estimateStatus = 'verified';
			})
			.catch((err: unknown) => {
				if (err instanceof DOMException && err.name === 'AbortError') return;
				estimateError = err instanceof Error ? err.message : '';
				estimateStatus = 'error';
			});
	}

	function finishLabel(id: ExhaustFinish): string {
		const found = finishOptions.find((f) => f.id === id);
		if (!found) return id;
		return isEn ? found.labelEn : found.labelId;
	}

	onMount(() => {
		try {
			const raw = localStorage.getItem(DRAFT_KEY);
			if (raw) {
				const parsed = JSON.parse(raw) as Record<string, unknown>;
				if (
					parsed.exhaustTier === 'standar_racing' ||
					parsed.exhaustTier === 'full_system_racing'
				) {
					exhaustTier = parsed.exhaustTier;
				}
				if (typeof parsed.selectedBikePreset === 'string') {
					selectedBikePreset = parsed.selectedBikePreset;
				}
				if (typeof parsed.vehicleBrand === 'string') vehicleBrand = parsed.vehicleBrand;
				if (typeof parsed.vehicleModel === 'string') vehicleModel = parsed.vehicleModel;
				if (typeof parsed.vehicleYear === 'number') vehicleYear = parsed.vehicleYear;
				if (typeof parsed.engineCc === 'number') engineCc = parsed.engineCc;
				if (typeof parsed.inletMm === 'number') inletMm = parsed.inletMm;
				if (typeof parsed.material === 'string') material = parsed.material;
				if (
					parsed.soundProfile === 'bass_adem' ||
					parsed.soundProfile === 'bass_padat' ||
					parsed.soundProfile === 'garing_racing'
				) {
					soundProfile = parsed.soundProfile;
				}
				if (typeof parsed.dbKiller === 'boolean') dbKiller = parsed.dbKiller;
				if (typeof parsed.exhaustUsage === 'string') exhaustUsage = parsed.exhaustUsage;
				if (typeof parsed.qty === 'number') qty = Math.max(1, parsed.qty);
				if (
					parsed.packagingType === 'plain' ||
					parsed.packagingType === 'maker_branded' ||
					parsed.packagingType === 'custom_branded'
				) {
					packagingType = parsed.packagingType;
				}
				if (typeof parsed.engravingText === 'string') engravingText = parsed.engravingText;
				if (typeof parsed.notes === 'string') notes = parsed.notes;
				if (typeof parsed.unifiedFinish === 'boolean') unifiedFinish = parsed.unifiedFinish;
				if (typeof parsed.globalFinish === 'string') globalFinish = parsed.globalFinish as ExhaustFinish;
				if (typeof parsed.headerType === 'string') headerType = parsed.headerType as HeaderType;
				if (typeof parsed.headerFinish === 'string') headerFinish = parsed.headerFinish as ExhaustFinish;
				if (typeof parsed.silencerShape === 'string') silencerShape = parsed.silencerShape as SilencerShape;
				if (typeof parsed.silencerLengthCm === 'number') silencerLengthCm = parsed.silencerLengthCm;
				if (typeof parsed.silencerFinish === 'string') silencerFinish = parsed.silencerFinish as ExhaustFinish;
				if (typeof parsed.endCapType === 'string') endCapType = parsed.endCapType as EndCapType;
				if (typeof parsed.endCapFinish === 'string') endCapFinish = parsed.endCapFinish as ExhaustFinish;
				if (
					parsed.baffleType === 'sarangan_full' ||
					parsed.baffleType === 'sarteng' ||
					parsed.baffleType === 'bor_boran'
				) {
					baffleType = parsed.baffleType;
				}
				if (
					parsed.heatShield === 'none' ||
					parsed.heatShield === 'oem_cover' ||
					parsed.heatShield === 'black_matte' ||
					parsed.heatShield === 'silver_metallic' ||
					parsed.heatShield === 'carbon_look'
				) {
					heatShield = parsed.heatShield;
				}
				if (typeof parsed.bracketType === 'string') bracketType = parsed.bracketType as BracketType;
			}
		} catch {
			// Ignore malformed draft
		}
		draftLoaded = true;
		return () => {
			estimateAbort?.abort();
			stopAudioPreview();
		};
	});

	$effect(() => {
		const snapshot = {
			exhaustTier,
			selectedBikePreset,
			vehicleBrand,
			vehicleModel,
			vehicleYear,
			engineCc,
			inletMm,
			material,
			soundProfile,
			dbKiller,
			exhaustUsage,
			qty,
			packagingType,
			engravingText,
			notes,
			unifiedFinish,
			globalFinish,
			headerType,
			headerFinish,
			silencerShape,
			silencerLengthCm,
			silencerFinish,
			endCapType,
			endCapFinish,
			baffleType,
			heatShield,
			bracketType
		};
		if (!draftLoaded) return;
		try {
			localStorage.setItem(DRAFT_KEY, JSON.stringify(snapshot));
			const now = new Date();
			draftSavedAt = `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`;
		} catch {
			// Ignore quota errors
		}
	});
</script>

<div class="space-y-6">
	<div class="flex flex-col gap-2 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-[-0.03em] text-ink sm:text-3xl">
				{isEn ? 'Modular Custom Exhaust Configurator' : 'Konfigurator Knalpot Custom Modular'}
			</h1>
			<p class="mt-1 max-w-[65ch] text-base text-ink-muted">
				{isEn
					? 'Combine swan-neck header, silencer body, end-cap, surface finish, and sound profile before digital proofing.'
					: 'Gabungkan leher angsa, tabung silincer, tutup belakang, warna finishing, dan karakter suara sebelum digital proofing bengkel.'}
			</p>
		</div>
		<div class="flex items-center gap-3 text-sm text-ink-muted">
			{#if draftSavedAt}
				<span class="tabular-nums">
					{isEn ? `Draft saved ${draftSavedAt}` : `Draf tersimpan ${draftSavedAt}`}
				</span>
			{/if}
			<button
				type="button"
				onclick={resetDraft}
				class="cursor-pointer rounded-lg border border-border bg-surface px-3 py-1.5 text-sm font-medium text-ink transition-[border-color,color] duration-150 hover:border-ink-muted"
			>
				{isEn ? 'Reset' : 'Reset draf'}
			</button>
		</div>
	</div>

	<div class="grid items-start gap-8 lg:grid-cols-12">
		<!-- Left column: live 3D modular assembly + camera presets + sound character preview -->
		<div class="space-y-4 lg:sticky lg:top-22 lg:col-span-7">
			<ExhaustStage3D
				bind:this={stageRef}
				{parts}
				{dbKiller}
				{engravingText}
				{inletMm}
				theme={preferences.theme}
				lang={preferences.lang}
				{cameraPreset}
			/>

			<div class="flex flex-wrap items-center justify-between gap-3">
				<div
					role="group"
					aria-label={isEn ? 'Camera angle' : 'Sudut kamera'}
					class="inline-flex rounded-xl border border-border bg-surface p-1"
				>
					{#each [
						{ id: 'side', idLabel: 'Samping', enLabel: 'Side' },
						{ id: 'header', idLabel: 'Leher', enLabel: 'Header' },
						{ id: 'engraving', idLabel: 'Grafir', enLabel: 'Laser' },
						{ id: 'rear', idLabel: 'Tutup & dB', enLabel: 'Outlet' }
					] as view}
						<button
							type="button"
							aria-pressed={cameraPreset === view.id}
							onclick={() => {
								const next = view.id as ExhaustCameraPreset;
								cameraPreset = next;
								stageRef?.focusPreset(next);
							}}
							class="cursor-pointer rounded-lg px-3 py-1.5 text-sm font-medium transition-[background-color,color] duration-150 {cameraPreset ===
							view.id
								? 'bg-surface-alt text-ink'
								: 'text-ink-muted hover:text-ink'}"
						>
							{isEn ? view.enLabel : view.idLabel}
						</button>
					{/each}
				</div>

				<button
					type="button"
					onclick={playSoundCharacter}
					class="cursor-pointer rounded-xl border border-border bg-surface px-3.5 py-2 text-sm font-medium text-ink transition-[border-color,background-color] duration-150 hover:border-ink-muted"
				>
					{#if isPlayingAudio}
						{isEn ? 'Stop sound sample' : 'Hentikan simulasi suara'}
					{:else}
						{isEn ? 'Preview sound character' : 'Dengar simulasi suara'}
					{/if}
				</button>
			</div>

			<div class="grid grid-cols-2 gap-x-6 gap-y-3 border-t border-border pt-4 text-sm sm:grid-cols-4">
				<div>
					<div class="text-ink-muted">{isEn ? 'Header' : 'Leher angsa'}</div>
					<div class="font-medium text-ink">
						{headerType === 'slip_on'
							? 'Slip-On'
							: headerType === 'bending_standard'
								? isEn
									? 'Standard bend'
									: 'Bending mulus'
								: 'Pie-Cut TIG'}
					</div>
				</div>
				<div>
					<div class="text-ink-muted">{isEn ? 'Silencer' : 'Silincer'}</div>
					<div class="font-medium text-ink tabular-nums">
						{silencerShape} · {silencerLengthCm} cm
					</div>
				</div>
				<div>
					<div class="text-ink-muted">{isEn ? 'Finish' : 'Warna'}</div>
					<div class="font-medium text-ink">{finishLabel(parts.silencer_finish)}</div>
				</div>
				<div>
					<div class="text-ink-muted">{isEn ? 'Baffle / sound' : 'Sarangan & suara'}</div>
					<div class="font-medium text-ink">
						{baffleType === 'sarangan_full'
							? 'Sarangan full'
							: baffleType === 'sarteng'
								? 'Sarteng'
								: 'Bor-boran'}
					</div>
				</div>
			</div>
		</div>

		<!-- Right column: modular controls + specs + price summary -->
		<form
			onsubmit={(e) => {
				e.preventDefault();
				openSummary();
			}}
			class="space-y-6 rounded-2xl border border-border bg-surface p-6 lg:col-span-5"
		>
			<div class="space-y-3">
				<div
					role="group"
					aria-label={isEn ? 'Base exhaust series' : 'Seri dasar knalpot'}
					class="grid grid-cols-2 rounded-xl border border-border bg-surface-alt p-1"
				>
					<button
						type="button"
						aria-pressed={exhaustTier === 'standar_racing'}
						onclick={() => applyTierPreset('standar_racing')}
						class="cursor-pointer rounded-lg px-2.5 py-2 text-left transition-[background-color,color] duration-150 {exhaustTier ===
						'standar_racing'
							? 'bg-surface text-ink shadow-xs'
							: 'text-ink-muted hover:text-ink'}"
					>
						<div class="text-sm font-semibold">
							{isEn ? 'Standar Racing' : 'Standar Racing'}
						</div>
						<div class="text-sm text-ink-muted tabular-nums">
							{isEn ? 'From Rp290k' : 'Mulai Rp290rb'}
						</div>
					</button>
					<button
						type="button"
						aria-pressed={exhaustTier === 'full_system_racing'}
						onclick={() => applyTierPreset('full_system_racing')}
						class="cursor-pointer rounded-lg px-2.5 py-2 text-left transition-[background-color,color] duration-150 {exhaustTier ===
						'full_system_racing'
							? 'bg-surface text-ink shadow-xs'
							: 'text-ink-muted hover:text-ink'}"
					>
						<div class="text-sm font-semibold">
							{isEn ? 'Full System / TIG' : 'Full System / TIG'}
						</div>
						<div class="text-sm text-ink-muted tabular-nums">
							{isEn ? 'From Rp850k' : 'Mulai Rp850rb'}
						</div>
					</button>
				</div>

				<div>
					<label for="quick-bike" class="block text-sm font-medium text-ink">
						{isEn ? 'Quick fitment preset (PNP)' : 'Preset motor populer (PNP)'}
					</label>
					<select
						id="quick-bike"
						value={selectedBikePreset}
						onchange={(e) => applyBikePreset((e.currentTarget as HTMLSelectElement).value)}
						class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
					>
						{#each bikePresets as bike}
							<option value={bike.id}>
								{bike.brand} {bike.label} ({bike.cc} cc · inlet {bike.inletMm}mm)
							</option>
						{/each}
					</select>
				</div>
			</div>

			<div
				role="tablist"
				aria-label={isEn ? 'Configuration sections' : 'Bagian konfigurasi'}
				class="grid grid-cols-3 rounded-xl border border-border bg-surface-alt p-1"
			>
				{#each [
					{ id: 'parts', idLabel: 'Bagian & warna', enLabel: 'Parts & color' },
					{ id: 'sound', idLabel: 'Suara & grafir', enLabel: 'Sound & laser' },
					{ id: 'specs', idLabel: 'Motor & kemas', enLabel: 'Bike & pack' }
				] as tab}
					<button
						type="button"
						role="tab"
						aria-selected={activeTab === tab.id}
						onclick={() => (activeTab = tab.id as 'parts' | 'sound' | 'specs')}
						class="cursor-pointer rounded-lg px-2 py-2 text-sm font-medium transition-[background-color,color] duration-150 {activeTab ===
						tab.id
							? 'bg-surface text-ink shadow-xs'
							: 'text-ink-muted hover:text-ink'}"
					>
						{isEn ? tab.enLabel : tab.idLabel}
					</button>
				{/each}
			</div>

			{#if activeTab === 'parts'}
				<div class="space-y-5">
					<div>
						<label for="header-type" class="block text-sm font-medium text-ink">
							{isEn ? 'Header / swan-neck pipe' : 'Leher angsa (header)'}
						</label>
						<select
							id="header-type"
							bind:value={headerType}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="bending_standard">
								{exhaustTier === 'standar_racing'
									? isEn
										? 'PNP bent swan-neck (included)'
										: 'Leher angsa bending PNP (termasuk)'
									: isEn
										? 'Standard bent swan-neck (+Rp220.000)'
										: 'Leher angsa bending mulus (+Rp220.000)'}
							</option>
							<option value="pie_cut_tig">
								{exhaustTier === 'standar_racing'
									? isEn
										? 'Pie-Cut TIG welded swan-neck (+Rp240.000)'
										: 'Leher cacing las TIG pie-cut (+Rp240.000)'
									: isEn
										? 'Pie-Cut TIG welded swan-neck (+Rp380.000)'
										: 'Leher cacing las TIG pie-cut (+Rp380.000)'}
							</option>
							<option value="slip_on">
								{isEn ? 'Slip-On only (no header)' : 'Slip-On saja (tanpa leher)'}
							</option>
						</select>
					</div>

					<div class="grid gap-4 sm:grid-cols-2">
						<div>
							<label for="silencer-shape" class="block text-sm font-medium text-ink">
								{isEn ? 'Silencer profile' : 'Bentuk tabung silincer'}
							</label>
							<select
								id="silencer-shape"
								bind:value={silencerShape}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							>
								<option value="round">{isEn ? 'Round cylinder' : 'Bulat (standar)'}</option>
								<option value="oval">{isEn ? 'Oval (+Rp65.000)' : 'Oval (+Rp65.000)'}</option>
								<option value="hexagonal">
									{isEn ? 'Hexagonal racing (+Rp95.000)' : 'Hexagonal racing (+Rp95.000)'}
								</option>
							</select>
						</div>

						<div>
							<label for="silencer-length" class="block text-sm font-medium text-ink">
								{isEn ? 'Barrel length' : 'Panjang tabung'}
							</label>
							<select
								id="silencer-length"
								bind:value={silencerLengthCm}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink tabular-nums"
							>
								<option value={22}>22 cm ({isEn ? 'Shorty' : 'Pendek / garing'})</option>
								<option value={28}>28 cm ({isEn ? 'Standard' : 'Standar'})</option>
								<option value={35}>35 cm ({isEn ? 'Long +Rp45.000' : 'Panjang adem +Rp45.000'})</option>
							</select>
						</div>
					</div>

					<div class="grid gap-4 sm:grid-cols-2">
						<div>
							<label for="endcap-type" class="block text-sm font-medium text-ink">
								{isEn ? 'End-cap / tip style' : 'Tutup / moncong belakang'}
							</label>
							<select
								id="endcap-type"
								bind:value={endCapType}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							>
								<option value="copy_cms">
									{isEn ? 'Copy CMS tip (+Rp45.000)' : 'Moncong Copy CMS (+Rp45.000)'}
								</option>
								<option value="moncong_jenong">
									{isEn ? 'Domed Jenong tip (+Rp55.000)' : 'Moncong Jenong (+Rp55.000)'}
								</option>
								<option value="conical">{isEn ? 'Conical taper' : 'Kerucut (conical)'}</option>
								<option value="slash_cut">
									{isEn ? 'Slash-cut (+Rp35.000)' : 'Potong serong (+Rp35.000)'}
								</option>
								<option value="flat_cnc">
									{isEn ? 'Flat CNC billet (+Rp60.000)' : 'Flat CNC billet (+Rp60.000)'}
								</option>
								<option value="carbon_tip">
									{isEn ? 'Carbon tip (+Rp140.000)' : 'Tutup carbon (+Rp140.000)'}
								</option>
							</select>
						</div>

						<div>
							<label for="heat-shield" class="block text-sm font-medium text-ink">
								{isEn ? 'Side heat shield' : 'Tameng / cover knalpot'}
							</label>
							<select
								id="heat-shield"
								bind:value={heatShield}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							>
								<option value="silver_metallic">
									{isEn ? 'Laser-cut silver shield (+Rp55.000)' : 'Tameng laser-cut silver (+Rp55.000)'}
								</option>
								<option value="black_matte">
									{isEn ? 'Laser-cut matte black (+Rp55.000)' : 'Tameng laser-cut hitam (+Rp55.000)'}
								</option>
								<option value="oem_cover">
									{isEn ? 'OEM matte black cover (+Rp25.000)' : 'Cover OEM hitam (+Rp25.000)'}
								</option>
								<option value="carbon_look">
									{isEn ? 'Carbon look shield (+Rp95.000)' : 'Tameng carbon look (+Rp95.000)'}
								</option>
								<option value="none">{isEn ? 'No shield (clean barrel)' : 'Tanpa tameng (polos)'}</option>
							</select>
						</div>
					</div>

					<div>
						<label for="bracket-type" class="block text-sm font-medium text-ink">
							{isEn ? 'Mounting bracket' : 'Dudukan bracket'}
						</label>
						<select
							id="bracket-type"
							bind:value={bracketType}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="matic_arm">
								{isEn ? 'Matic arm (Beat / Vario / Mio)' : 'Lengan matic (Beat / Vario / Mio)'}
							</option>
							<option value="welded_tab">
								{isEn ? 'Welded tab (NMAX / Aerox / PCX)' : 'Las pendek (NMAX / Aerox / PCX)'}
							</option>
							<option value="strap_clamp">
								{isEn ? 'Strap clamp (+Rp35.000)' : 'Klem sabuk (+Rp35.000)'}
							</option>
						</select>
					</div>

					<div class="space-y-4 border-t border-border pt-4">
						<div class="flex items-center justify-between gap-2">
							<span class="text-sm font-semibold text-ink">
								{isEn ? 'Color & surface finish' : 'Warna & finishing permukaan'}
							</span>
							<label class="inline-flex cursor-pointer items-center gap-2 text-sm text-ink-muted">
								<input
									type="checkbox"
									bind:checked={unifiedFinish}
									class="h-4 w-4 accent-accent"
								/>
								<span>{isEn ? 'Match all parts' : 'Samakan semua bagian'}</span>
							</label>
						</div>

						{#if unifiedFinish}
							<div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
								{#each finishOptions as opt}
									<button
										type="button"
										onclick={() => (globalFinish = opt.id)}
										class="flex cursor-pointer items-center gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-[border-color,background-color] duration-150 {globalFinish ===
										opt.id
											? 'border-accent bg-accent-soft text-ink'
											: 'border-border bg-surface text-ink-muted hover:border-ink-muted hover:text-ink'}"
									>
										<span
											aria-hidden="true"
											class="h-4 w-4 shrink-0 rounded-full border border-border"
											style:background={opt.swatch}
										></span>
										<span class="truncate">{isEn ? opt.labelEn : opt.labelId}</span>
									</button>
								{/each}
							</div>
							{#if globalFinish === 'carbon_look' && headerType !== 'slip_on'}
								<p class="text-sm text-warn">
									{isEn
										? 'Carbon look applies to silencer & end-cap; header stays metallic for heat durability.'
										: 'Carbon diterapkan pada silincer & tutup; leher tetap metalik agar tahan panas.'}
								</p>
							{/if}
						{:else}
							{#if headerType !== 'slip_on'}
								<div>
									<span class="block text-sm font-medium text-ink-muted">
										{isEn ? 'Header pipe color' : 'Warna leher angsa'}
									</span>
									<div class="mt-1.5 grid grid-cols-2 gap-2">
										{#each finishOptions.filter((o) => o.allowOnHeader) as opt}
											<button
												type="button"
												onclick={() => (headerFinish = opt.id)}
												class="flex cursor-pointer items-center gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-[border-color,background-color] duration-150 {headerFinish ===
												opt.id
													? 'border-accent bg-accent-soft text-ink'
													: 'border-border bg-surface text-ink-muted hover:border-ink-muted hover:text-ink'}"
											>
												<span
													aria-hidden="true"
													class="h-4 w-4 shrink-0 rounded-full border border-border"
													style:background={opt.swatch}
												></span>
												<span class="truncate">{isEn ? opt.labelEn : opt.labelId}</span>
											</button>
										{/each}
									</div>
								</div>
							{/if}

							<div>
								<span class="block text-sm font-medium text-ink-muted">
									{isEn ? 'Silencer barrel color' : 'Warna tabung silincer'}
								</span>
								<div class="mt-1.5 grid grid-cols-2 gap-2">
									{#each finishOptions as opt}
										<button
											type="button"
											onclick={() => (silencerFinish = opt.id)}
											class="flex cursor-pointer items-center gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-[border-color,background-color] duration-150 {silencerFinish ===
											opt.id
												? 'border-accent bg-accent-soft text-ink'
												: 'border-border bg-surface text-ink-muted hover:border-ink-muted hover:text-ink'}"
										>
											<span
												aria-hidden="true"
												class="h-4 w-4 shrink-0 rounded-full border border-border"
												style:background={opt.swatch}
											></span>
											<span class="truncate">{isEn ? opt.labelEn : opt.labelId}</span>
										</button>
									{/each}
								</div>
							</div>

							{#if endCapType !== 'carbon_tip'}
								<div>
									<span class="block text-sm font-medium text-ink-muted">
										{isEn ? 'End-cap color' : 'Warna tutup belakang'}
									</span>
									<div class="mt-1.5 grid grid-cols-2 gap-2">
										{#each finishOptions as opt}
											<button
												type="button"
												onclick={() => (endCapFinish = opt.id)}
												class="flex cursor-pointer items-center gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-[border-color,background-color] duration-150 {endCapFinish ===
												opt.id
													? 'border-accent bg-accent-soft text-ink'
													: 'border-border bg-surface text-ink-muted hover:border-ink-muted hover:text-ink'}"
											>
												<span
													aria-hidden="true"
													class="h-4 w-4 shrink-0 rounded-full border border-border"
													style:background={opt.swatch}
												></span>
												<span class="truncate">{isEn ? opt.labelEn : opt.labelId}</span>
											</button>
										{/each}
									</div>
								</div>
							{/if}
						{/if}
					</div>
				</div>
			{:else if activeTab === 'sound'}
				<div class="space-y-5">
					<div>
						<span class="block text-sm font-medium text-ink">
							{isEn ? 'Internal baffle core (Sarangan)' : 'Tipe saringan dalam (Sarangan)'}
						</span>
						<div
							role="group"
							aria-label={isEn ? 'Internal baffle type' : 'Tipe sarangan'}
							class="mt-1.5 grid grid-cols-3 rounded-xl border border-border bg-surface-alt p-1"
						>
							{#each [
								{ id: 'sarangan_full', idLabel: 'Sarangan full', enLabel: 'Full baffle' },
								{ id: 'sarteng', idLabel: 'Sarteng (+20rb)', enLabel: 'Half (+20k)' },
								{ id: 'bor_boran', idLabel: 'Bor-boran (+30rb)', enLabel: 'Drilled (+30k)' }
							] as baf}
								<button
									type="button"
									aria-pressed={baffleType === baf.id}
									onclick={() => selectBaffleType(baf.id as BaffleType)}
									class="cursor-pointer rounded-lg px-2 py-2 text-sm font-medium transition-[background-color,color] duration-150 {baffleType ===
									baf.id
										? 'bg-surface text-ink shadow-xs'
										: 'text-ink-muted hover:text-ink'}"
								>
									{isEn ? baf.enLabel : baf.idLabel}
								</button>
							{/each}
						</div>
					</div>

					<div>
						<span class="block text-sm font-medium text-ink">
							{isEn ? 'Sound character preset' : 'Karakter suara knalpot'}
						</span>
						<div class="mt-2 grid gap-2">
							{#each [
								{
									id: 'bass_adem',
									titleId: 'Bass adem (harian)',
									titleEn: 'Deep quiet bass (daily)',
									descId: 'Saringan penuh, tabung 35 cm, ramah lingkungan jalan raya.',
									descEn: 'Full baffle, 35 cm barrel, street-friendly tone.'
								},
								{
									id: 'bass_padat',
									titleId: 'Bass padat',
									titleEn: 'Punchy mid-bass',
									descId: 'Saringan setengah, tabung 28 cm, bulat berisi di RPM menengah.',
									descEn: 'Half baffle, 28 cm barrel, rich mid-RPM punch.'
								},
								{
									id: 'garing_racing',
									titleId: 'Garing / kompetisi',
									titleEn: 'Crisp high-rev / track',
									descId: 'Tabung pendek 22 cm free-flow, khusus sirkuit dan kompetisi.',
									descEn: 'Shorty 22 cm free-flow, intended for closed-circuit track.'
								}
							] as prof}
								<button
									type="button"
									onclick={() => selectSoundProfile(prof.id as SoundProfile)}
									class="cursor-pointer rounded-xl border p-3 text-left transition-[border-color,background-color] duration-150 {soundProfile ===
									prof.id
										? 'border-accent bg-accent-soft'
										: 'border-border bg-surface hover:border-ink-muted'}"
								>
									<div class="text-base font-semibold text-ink">
										{isEn ? prof.titleEn : prof.titleId}
									</div>
									<div class="mt-0.5 text-sm text-ink-muted">
										{isEn ? prof.descEn : prof.descId}
									</div>
								</button>
							{/each}
						</div>
					</div>

					<div class="flex items-center justify-between rounded-xl border border-border bg-surface-alt px-4 py-3">
						<div>
							<label for="db-killer-toggle" class="block text-sm font-medium text-ink">
								{isEn ? 'Install removable dB killer' : 'Pasang dB killer (bisa lepas-pasang)'}
							</label>
							<span class="text-sm text-ink-muted">
								{isEn ? 'Visible in the Outlet camera angle.' : 'Terlihat langsung di sudut kamera Tutup & dB.'}
							</span>
						</div>
						<input
							id="db-killer-toggle"
							type="checkbox"
							bind:checked={dbKiller}
							class="h-5 w-5 cursor-pointer accent-accent"
						/>
					</div>

					<div>
						<label for="exhaust-usage" class="block text-sm font-medium text-ink">
							{isEn ? 'Usage classification' : 'Kategori penggunaan'}
						</label>
						<select
							id="exhaust-usage"
							bind:value={exhaustUsage}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="daily_street">
								{isEn ? 'Daily street (noise compliant)' : 'Harian / jalan raya (ramah kebisingan)'}
							</option>
							<option value="track_competition">
								{isEn ? 'Track / closed competition' : 'Balap / sirkuit / kompetisi'}
							</option>
						</select>
						{#if exhaustUsage === 'track_competition'}
							<p class="mt-1.5 text-sm text-warn">
								{isEn
									? 'Compliance note: competition variants are intended for closed circuits only.'
									: 'Catatan kepatuhan: varian kompetisi hanya disarankan untuk penggunaan sirkuit tertutup.'}
							</p>
						{/if}
					</div>

					<div>
						<label for="silincer-laser" class="block text-sm font-medium text-ink">
							{isEn
								? 'Silencer laser engraving text (+Rp50.000, optional)'
								: 'Teks grafir laser silincer (+Rp50.000, opsional)'}
						</label>
						<input
							id="silincer-laser"
							bind:value={engravingText}
							maxlength="26"
							onfocus={() => (cameraPreset = 'engraving')}
							placeholder="Contoh: NMAX GARAGE 07"
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						/>
						<p class="mt-1 text-sm text-ink-muted">
							{isEn
								? 'Updates live on the 3D barrel. Leave empty to remove laser fee.'
								: 'Langsung tampil pada tabung 3D. Kosongkan jika tanpa biaya grafir.'}
						</p>
					</div>
				</div>
			{:else}
				<div class="space-y-4">
					<div class="grid gap-4 sm:grid-cols-2">
						<div>
							<label for="vehicle-brand" class="block text-sm font-medium text-ink">
								{isEn ? 'Motorcycle brand' : 'Merk motor'}
							</label>
							<input
								id="vehicle-brand"
								bind:value={vehicleBrand}
								required
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							/>
						</div>
						<div>
							<label for="vehicle-model" class="block text-sm font-medium text-ink">
								{isEn ? 'Model / series' : 'Tipe / model'}
							</label>
							<input
								id="vehicle-model"
								bind:value={vehicleModel}
								required
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							/>
						</div>
					</div>

					<div class="grid gap-4 sm:grid-cols-3">
						<div>
							<label for="vehicle-year" class="block text-sm font-medium text-ink">
								{isEn ? 'Year' : 'Tahun'}
							</label>
							<input
								id="vehicle-year"
								type="number"
								min="1970"
								max="2030"
								bind:value={vehicleYear}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink tabular-nums"
							/>
						</div>
						<div>
							<label for="engine-cc" class="block text-sm font-medium text-ink">
								{isEn ? 'Engine (cc)' : 'Kapasitas (cc)'}
							</label>
							<input
								id="engine-cc"
								type="number"
								min="50"
								max="2500"
								bind:value={engineCc}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink tabular-nums"
							/>
						</div>
						<div>
							<label for="inlet-mm" class="block text-sm font-medium text-ink">
								{isEn ? 'Inlet (mm)' : 'Inlet (mm)'}
							</label>
							<select
								id="inlet-mm"
								bind:value={inletMm}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink tabular-nums"
							>
								<option value={38}>38 mm</option>
								<option value={50}>50 mm</option>
								<option value={51}>51 mm</option>
							</select>
						</div>
					</div>

					<div class="grid gap-4 sm:grid-cols-2">
						<div>
							<label for="exhaust-material" class="block text-sm font-medium text-ink">
								{isEn ? 'Base metal' : 'Material dasar'}
							</label>
							<select
								id="exhaust-material"
								bind:value={material}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							>
								<option value="stainless_304">Stainless Steel 304</option>
								<option value="titanium">Titanium</option>
							</select>
						</div>
						<div>
							<label for="exhaust-qty" class="block text-sm font-medium text-ink">
								{isEn ? 'Quantity' : 'Jumlah unit'}
							</label>
							<input
								id="exhaust-qty"
								type="number"
								min="1"
								bind:value={qty}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink tabular-nums"
							/>
						</div>
					</div>

					<div>
						<label for="exhaust-packaging" class="block text-sm font-medium text-ink">
							{isEn ? 'Packaging option' : 'Opsi kemasan pengiriman'}
						</label>
						<select
							id="exhaust-packaging"
							bind:value={packagingType}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="plain">
								{isEn ? 'Plain unbranded box' : 'Polos (kardus netral tanpa logo)'}
							</option>
							<option value="maker_branded">
								{isEn ? 'maker.id standard branding' : 'Branding maker.id'}
							</option>
							<option value="custom_branded">
								{isEn
									? 'Custom client logo (+Rp20.000/unit)'
									: 'Custom branding logo klien (+Rp20.000/unit)'}
							</option>
						</select>
					</div>

					<div>
						<label for="exhaust-notes" class="block text-sm font-medium text-ink">
							{isEn ? 'Workshop notes (optional)' : 'Catatan untuk bengkel (opsional)'}
						</label>
						<textarea
							id="exhaust-notes"
							rows="2"
							bind:value={notes}
							placeholder={isEn
								? 'e.g. Bore-up 180cc, needs O2 sensor bung'
								: 'Contoh: Mesin bore-up 180cc, butuh lubang sensor O2'}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2 text-base text-ink"
						></textarea>
					</div>
				</div>
			{/if}

			<!-- Price breakdown & single Primary CTA -->
			<div class="space-y-3 rounded-xl bg-surface-alt p-4">
				<div class="space-y-1 text-sm tabular-nums">
					<div class="flex justify-between text-ink-muted">
						<span>{isEn ? 'Base + modular parts' : 'Dasar + part modular'}</span>
						<span>{formatIdr(unitPriceIdr)} x {safeQty}</span>
					</div>
					{#if discountPct > 0}
						<div class="flex justify-between text-ok">
							<span>{isEn ? `Community tier discount (${discountPct}%)` : `Diskon kuantitas (${discountPct}%)`}</span>
							<span>-{formatIdr(unitPriceIdr * safeQty - subtotalIdr)}</span>
						</div>
					{/if}
					{#if packagingFeeIdr > 0}
						<div class="flex justify-between text-ink-muted">
							<span>{isEn ? 'Custom branding packaging' : 'Kemasan custom branding'}</span>
							<span>{formatIdr(packagingFeeIdr)}</span>
						</div>
					{/if}
					<div class="flex justify-between text-ink-muted">
						<span>{isEn ? 'Mandatory wood crating' : 'Packing kayu wajib'}</span>
						<span>{formatIdr(WOOD_CRATING_IDR)}</span>
					</div>
				</div>

				<div class="flex items-center justify-between gap-4 border-t border-border pt-3">
					<div>
						<div class="text-sm text-ink-muted">{isEn ? 'Estimated total' : 'Estimasi total'}</div>
						<div class="text-lg font-bold text-ink tabular-nums">
							{formatIdr(estimatedTotalIdr)}
						</div>
					</div>
					<button
						type="submit"
						class="cursor-pointer rounded-xl bg-accent px-5 py-2.5 text-sm font-semibold text-accent-ink transition-[background-color] duration-150 hover:bg-accent-hover"
					>
						{isEn ? 'Review brief & proofing' : 'Tinjau brief & proofing'}
					</button>
				</div>
			</div>
		</form>
	</div>
</div>

<dialog
	bind:this={summaryDialog}
	class="m-auto w-full max-w-xl rounded-2xl border border-border bg-surface p-6 text-ink backdrop:bg-black/50"
>
	<div class="space-y-4">
		<div class="flex items-start justify-between gap-4">
			<div>
				<h2 class="text-lg font-semibold text-ink">
					{isEn ? 'Production Ticket Brief Preview' : 'Ringkasan Brief Tiket Produksi'}
				</h2>
				<p class="mt-0.5 text-sm text-ink-muted">
					{isEn
						? 'Sent to your verified exhaust workshop partner for digital proofing before welding.'
						: 'Dikirim ke Mitra bengkel knalpot untuk digital proofing sebelum proses las dimulai.'}
				</p>
			</div>
			<button
				type="button"
				onclick={() => summaryDialog?.close()}
				class="cursor-pointer rounded-lg border border-border px-2.5 py-1 text-sm text-ink-muted hover:text-ink"
			>
				{isEn ? 'Close' : 'Tutup'}
			</button>
		</div>

		{#if capturedSnapshot}
			<img
				src={capturedSnapshot}
				alt={isEn ? '3D exhaust configuration snapshot' : 'Tangkapan pratinjau 3D knalpot'}
				class="w-full rounded-xl border border-border bg-surface-alt object-contain"
			/>
		{/if}

		<div class="grid grid-cols-2 gap-3 text-sm">
			<div>
				<div class="text-ink-muted">{isEn ? 'Vehicle' : 'Motor'}</div>
				<div class="font-medium text-ink">
					{briefPayload.vehicle_brand} {briefPayload.vehicle_model} ({briefPayload.vehicle_year}, {briefPayload.engine_cc} cc)
				</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Packaging' : 'Kemasan'}</div>
				<div class="font-medium text-ink">{packagingType}</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Modular parts' : 'Rakitan bagian'}</div>
				<div class="font-medium text-ink">
					{parts.header_type}, {parts.silencer_shape} {parts.silencer_length_cm}cm, {parts.end_cap_type}
				</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Total estimate' : 'Estimasi total'}</div>
				<div class="font-semibold text-ink tabular-nums">
					{formatIdr(serverEstimate ? serverEstimate.total_idr : estimatedTotalIdr)}
				</div>
				{#if estimateStatus === 'loading'}
					<div class="mt-0.5 text-sm text-ink-muted">
						{isEn ? 'Verifying price with server...' : 'Memverifikasi harga ke server...'}
					</div>
				{:else if estimateStatus === 'verified' && serverEstimate}
					<div class="mt-0.5 text-sm text-ok tabular-nums">
						{isEn
							? `Server verified · SLA ${serverEstimate.estimated_sla_days} days`
							: `Terverifikasi server · SLA ${serverEstimate.estimated_sla_days} hari`}
					</div>
				{:else if estimateStatus === 'error'}
					<div class="mt-0.5 text-sm text-ink-muted">
						{estimateError
							? isEn
								? `Using local estimate (${estimateError})`
								: `Memakai estimasi lokal (${estimateError})`
							: isEn
								? 'Using local estimate (server unreachable)'
								: 'Memakai estimasi lokal (server belum terjangkau)'}
					</div>
				{:else if estimateStatus === 'local'}
					<div class="mt-0.5 text-sm text-ink-muted">
						{isEn ? 'Local estimate (API URL not set)' : 'Estimasi lokal (URL API belum diatur)'}
					</div>
				{/if}
			</div>
		</div>

		<details class="rounded-xl border border-border bg-surface-alt p-3 text-sm">
			<summary class="cursor-pointer font-medium text-ink">
				{isEn ? 'View structured JSON brief (custom_brief)' : 'Lihat JSON terstruktur (custom_brief)'}
			</summary>
			<pre class="mt-2 max-h-48 overflow-auto text-sm text-ink-muted">{JSON.stringify(briefPayload, null, 2)}</pre>
		</details>
	</div>
</dialog>
