<script lang="ts">
	import { onMount } from 'svelte';
	import ExhaustStage3D, { type ExhaustCameraPreset } from '$lib/components/ExhaustStage3D.svelte';
	import {
		analyzeExhaustAcoustics,
		MotorcycleExhaustSynth,
		type ExhaustTelemetry
	} from '$lib/audio/exhaustSynth';
	import { EXHAUST_TEMPLATE_ID, fetchPricingEstimate } from '$lib/api';
	import { preferences } from '$lib/state/preferences.svelte';
	import {
		calcExhaustUnitPriceIdr,
		exhaustRequiresWoodCrating,
		formatIdr,
		tierDiscountPct,
		type BaffleType,
		type BracketType,
		type EndCapType,
		type ExhaustBrief,
		type ExhaustFinish,
		type ExhaustParts,
		type ExhaustScope,
		type ExhaustTier,
		type HeaderType,
		type HeatShieldType,
		type PackagingType,
		type PriceEstimateResponse,
		type SilencerShape
	} from '$lib/types/api';

	const DRAFT_KEY = 'maker-id:exhaust-draft:v3';
	const BRANDING_FEE_PER_UNIT = 20_000;
	const WOOD_CRATING_IDR = 35_000;

	type SoundRecipeId = 'adem_harian' | 'padat_standar' | 'gerung_moge' | 'garing_sirkuit';
	type StandalonePartScope = 'silencer_only' | 'header_only' | 'heat_shield_only';

	interface BikePreset {
		id: string;
		label: string;
		brand: string;
		model: string;
		cc: number;
		inletMm: number;
		bracket: BracketType;
	}

	interface SoundRecipe {
		id: SoundRecipeId;
		titleId: string;
		titleEn: string;
		soundGoalId: string;
		soundGoalEn: string;
		recipeComboId: string;
		recipeComboEn: string;
		tier: ExhaustTier;
		headerType: HeaderType;
		headerFinish: ExhaustFinish;
		silencerShape: SilencerShape;
		silencerLengthCm: number;
		silencerFinish: ExhaustFinish;
		endCapType: EndCapType;
		endCapFinish: ExhaustFinish;
		baffleType: BaffleType;
		heatShield: HeatShieldType;
		dbKiller: boolean;
		usage: 'daily_street' | 'track_competition';
	}

	interface ChamberPreset {
		id: string;
		titleId: string;
		titleEn: string;
		noteId: string;
		noteEn: string;
		shape: SilencerShape;
		lengthCm: number;
		baffle: BaffleType;
		dbKiller: boolean;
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
			id: 'sport150',
			label: 'Sport 150cc (R15 / CBR150)',
			brand: 'Yamaha',
			model: 'R15M',
			cc: 155,
			inletMm: 50,
			bracket: 'strap_clamp'
		},
		{
			id: 'sport250',
			label: 'Sport 250cc Twin (R25 / CBR250RR)',
			brand: 'Honda',
			model: 'CBR250RR',
			cc: 250,
			inletMm: 51,
			bracket: 'strap_clamp'
		}
	];

	const soundRecipes: SoundRecipe[] = [
		{
			id: 'adem_harian',
			titleId: 'Adem Bulat Harian',
			titleEn: 'Smooth Street Bass',
			soundGoalId: 'Bass lembut ramah lingkungan komplek, tetap berisi saat tarikan awal.',
			soundGoalEn: 'Deep neighborhood-friendly bass with smooth low-RPM torque.',
			recipeComboId: 'Leher bending + Tabung bulat 35 cm + Sarangan full + Copy CMS + dB killer',
			recipeComboEn: 'Bent header + 35 cm round barrel + Full baffle + Copy CMS + dB killer',
			tier: 'standar_racing',
			headerType: 'bending_standard',
			headerFinish: 'silver_metallic',
			silencerShape: 'round',
			silencerLengthCm: 35,
			silencerFinish: 'black_matte',
			endCapType: 'copy_cms',
			endCapFinish: 'silver_metallic',
			baffleType: 'sarangan_full',
			heatShield: 'silver_metallic',
			dbKiller: true,
			usage: 'daily_street'
		},
		{
			id: 'padat_standar',
			titleId: 'Bass Padat Ngisi',
			titleEn: 'Punchy Mid-Bass',
			soundGoalId: 'Karakter standar racing padat di RPM tengah, responsif untuk harian cepat.',
			soundGoalEn: 'Punchy mid-range bark tuned for spirited daily riding.',
			recipeComboId: 'Leher bending + Tabung oval 28 cm + Sarteng + Moncong jenong + dB killer',
			recipeComboEn: 'Bent header + 28 cm oval barrel + Half baffle + Domed tip + dB killer',
			tier: 'standar_racing',
			headerType: 'bending_standard',
			headerFinish: 'silver_metallic',
			silencerShape: 'oval',
			silencerLengthCm: 28,
			silencerFinish: 'black_matte',
			endCapType: 'moncong_jenong',
			endCapFinish: 'silver_metallic',
			baffleType: 'sarteng',
			heatShield: 'black_matte',
			dbKiller: true,
			usage: 'daily_street'
		},
		{
			id: 'gerung_moge',
			titleId: 'Bass Gerung Big-Bore',
			titleEn: 'Deep Big-Bore Resonance',
			soundGoalId: 'Nada bass dalam berwibawa dengan artikulasi pulsa tegas saat lepas gas.',
			soundGoalEn: 'Authoritative deep resonance with crisp pulse articulation on decel.',
			recipeComboId: 'Full system TIG + Leher pie-cut + Hexagonal 35 cm + Sarteng + Carbon tip',
			recipeComboEn: 'Full system TIG + Pie-cut header + 35 cm hex barrel + Half baffle + Carbon tip',
			tier: 'full_system_racing',
			headerType: 'pie_cut_tig',
			headerFinish: 'titanium_burn',
			silencerShape: 'hexagonal',
			silencerLengthCm: 35,
			silencerFinish: 'black_matte',
			endCapType: 'carbon_tip',
			endCapFinish: 'carbon_look',
			baffleType: 'sarteng',
			heatShield: 'none',
			dbKiller: true,
			usage: 'daily_street'
		},
		{
			id: 'garing_sirkuit',
			titleId: 'Garing Nyaring Kompetisi',
			titleEn: 'Crisp Track Free-Flow',
			soundGoalId: 'Teriak tajam di RPM tinggi dengan efek blebek dan letupan saat tutup gas.',
			soundGoalEn: 'Aggressive high-rev metallic bark with overrun pops on throttle chop.',
			recipeComboId: 'Full system TIG + Leher pie-cut + Shorty 22 cm + Bor-boran + Tanpa dB killer',
			recipeComboEn: 'Full system TIG + Pie-cut header + 22 cm shorty + Drilled core + No dB killer',
			tier: 'full_system_racing',
			headerType: 'pie_cut_tig',
			headerFinish: 'silver_metallic',
			silencerShape: 'round',
			silencerLengthCm: 22,
			silencerFinish: 'silver_metallic',
			endCapType: 'slash_cut',
			endCapFinish: 'silver_metallic',
			baffleType: 'bor_boran',
			heatShield: 'none',
			dbKiller: false,
			usage: 'track_competition'
		}
	];

	const chamberPresets: ChamberPreset[] = [
		{
			id: 'chamber_adem',
			titleId: 'Chamber Adem 35 cm',
			titleEn: 'Quiet 35 cm Chamber',
			noteId: 'Tabung panjang + sarangan full + dB killer',
			noteEn: '35 cm barrel + full baffle + dB killer',
			shape: 'round',
			lengthCm: 35,
			baffle: 'sarangan_full',
			dbKiller: true
		},
		{
			id: 'chamber_padat',
			titleId: 'Chamber Padat 28 cm',
			titleEn: 'Punchy 28 cm Chamber',
			noteId: 'Oval 28 cm + sarteng setengah',
			noteEn: '28 cm oval + half perforated core',
			shape: 'oval',
			lengthCm: 28,
			baffle: 'sarteng',
			dbKiller: true
		},
		{
			id: 'chamber_shorty',
			titleId: 'Chamber Shorty 22 cm',
			titleEn: 'Shorty 22 cm Track',
			noteId: 'Pendek 22 cm + bor-boran lepas',
			noteEn: '22 cm shorty + drilled race core',
			shape: 'round',
			lengthCm: 22,
			baffle: 'bor_boran',
			dbKiller: false
		}
	];

	let exhaustScope = $state<ExhaustScope>('full_assembly');
	let lastPartScope = $state<StandalonePartScope>('silencer_only');
	let exhaustTier = $state<ExhaustTier>('standar_racing');
	let selectedBikePreset = $state('vario160');

	let vehicleBrand = $state('Honda');
	let vehicleModel = $state('Vario 160');
	let vehicleYear = $state(2024);
	let engineCc = $state(160);
	let inletMm = $state(38);
	let material = $state('stainless_304');
	let dbKiller = $state(true);
	let exhaustUsage = $state('daily_street');
	let qty = $state(1);
	let packagingType = $state<PackagingType>('plain');
	let optionalWoodCrating = $state(false);
	let engravingText = $state('MAKER.ID');
	let notes = $state('');

	let unifiedFinish = $state(false);
	let globalFinish = $state<ExhaustFinish>('black_matte');

	let headerType = $state<HeaderType>('bending_standard');
	let headerFinish = $state<ExhaustFinish>('silver_metallic');
	let silencerShape = $state<SilencerShape>('round');
	let silencerLengthCm = $state(35);
	let silencerFinish = $state<ExhaustFinish>('black_matte');
	let endCapType = $state<EndCapType>('copy_cms');
	let endCapFinish = $state<ExhaustFinish>('silver_metallic');
	let baffleType = $state<BaffleType>('sarangan_full');
	let heatShield = $state<HeatShieldType>('silver_metallic');
	let bracketType = $state<BracketType>('matic_arm');

	let cameraPreset = $state<ExhaustCameraPreset>('side');
	let activeTab = $state<'sound' | 'parts' | 'specs'>('sound');
	let draftSavedAt = $state('');

	// Twist-throttle & real-time engine synthesizer state
	let synth: MotorcycleExhaustSynth | null = null;
	let throttleTrackEl: HTMLDivElement | undefined = $state();
	let isPullingThrottle = $state(false);
	let activeThrottlePointer: number | null = null;
	let gripPull = $state(0);
	let springRaf = 0;
	let telemetry = $state<ExhaustTelemetry>({
		running: false,
		rpm: 0,
		idleRpm: 1480,
		redlineRpm: 9200,
		rpmNormalized: 0,
		throttle: 0,
		liveDb: 0,
		isLimiter: false,
		isOverrun: false
	});

	// Production ticket handoff modal state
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
	let buyerName = $state('');
	let buyerWhatsapp = $state('');
	let submittedTicketRef = $state('');
	let copiedBrief = $state(false);
	let draftLoaded = false;

	let isEn = $derived(preferences.lang === 'en');
	let isPartOnlyMode = $derived(exhaustScope !== 'full_assembly');
	let canSimulateSound = $derived(
		exhaustScope === 'full_assembly' || exhaustScope === 'silencer_only'
	);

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
		scope: exhaustScope,
		tier: exhaustTier,
		header_type:
			exhaustScope === 'header_only' && headerType === 'slip_on'
				? 'bending_standard'
				: exhaustScope === 'silencer_only'
					? 'slip_on'
					: headerType,
		header_finish:
			unifiedFinish && globalFinish !== 'carbon_look' ? globalFinish : headerFinish,
		silencer_shape: silencerShape,
		silencer_length_cm: silencerLengthCm,
		silencer_finish: unifiedFinish ? globalFinish : silencerFinish,
		end_cap_type: endCapType,
		end_cap_finish: unifiedFinish ? globalFinish : endCapFinish,
		baffle_type: baffleType,
		heat_shield:
			exhaustScope === 'heat_shield_only' && heatShield === 'none'
				? 'silver_metallic'
				: heatShield,
		bracket_type: bracketType
	});

	let acoustics = $derived(analyzeExhaustAcoustics(parts, dbKiller, engineCc));
	let soundProfile = $derived(acoustics.matchedProfile);

	let activeRecipeId = $derived.by<SoundRecipeId | 'custom'>(() => {
		if (exhaustScope !== 'full_assembly') return 'custom';
		const found = soundRecipes.find(
			(r) =>
				r.tier === parts.tier &&
				r.headerType === parts.header_type &&
				r.silencerShape === parts.silencer_shape &&
				r.silencerLengthCm === parts.silencer_length_cm &&
				r.endCapType === parts.end_cap_type &&
				r.baffleType === parts.baffle_type &&
				r.dbKiller === dbKiller
		);
		return found ? found.id : 'custom';
	});

	let engravingApplicable = $derived(
		exhaustScope === 'full_assembly' ||
			exhaustScope === 'silencer_only' ||
			(exhaustScope === 'heat_shield_only' && parts.heat_shield !== 'oem_cover')
	);
	let hasEngraving = $derived(engravingApplicable && engravingText.trim().length > 0);
	let mandatoryWoodCrating = $derived(exhaustRequiresWoodCrating(parts));
	let useWoodCrating = $derived(mandatoryWoodCrating || optionalWoodCrating);

	let unitPriceIdr = $derived(calcExhaustUnitPriceIdr(parts, hasEngraving));
	let safeQty = $derived(Math.max(1, Math.floor(qty || 1)));
	let discountPct = $derived(tierDiscountPct(safeQty));
	let subtotalIdr = $derived(Math.floor((unitPriceIdr * safeQty * (100 - discountPct)) / 100));
	let packagingFeeIdr = $derived(
		packagingType === 'custom_branded' ? BRANDING_FEE_PER_UNIT * safeQty : 0
	);
	let woodCratingFeeIdr = $derived(useWoodCrating ? WOOD_CRATING_IDR : 0);
	let estimatedTotalIdr = $derived(subtotalIdr + packagingFeeIdr + woodCratingFeeIdr);

	let briefPayload = $derived<ExhaustBrief>({
		vehicle_brand: vehicleBrand.trim(),
		vehicle_model: vehicleModel.trim(),
		vehicle_year: vehicleYear,
		engine_cc: engineCc,
		system_type:
			exhaustScope === 'full_assembly'
				? parts.header_type === 'slip_on'
					? 'slip_on'
					: 'full_system'
				: exhaustScope,
		material,
		inlet_mm: inletMm,
		sound_profile: soundProfile,
		db_killer: dbKiller,
		exhaust_usage: exhaustUsage,
		parts,
		engraving_text: hasEngraving ? engravingText.trim() : undefined,
		notes: notes.trim() || undefined
	});

	// Keep live audio synthesizer parameters synchronized with every part tweak
	$effect(() => {
		synth?.updateParams({
			parts,
			dbKiller,
			engineCc,
			material
		});
	});

	function setOrderMode(mode: 'full' | 'part_only') {
		if (mode === 'full') {
			exhaustScope = 'full_assembly';
			if (headerType === 'slip_on') headerType = 'bending_standard';
			activeTab = 'sound';
			cameraPreset = 'side';
			stageRef?.focusPreset('side');
		} else {
			selectStandalonePart(lastPartScope);
		}
	}

	function selectStandalonePart(nextScope: StandalonePartScope) {
		lastPartScope = nextScope;
		exhaustScope = nextScope;
		activeTab = 'parts';
		if (nextScope === 'header_only') {
			if (headerType === 'slip_on') headerType = 'bending_standard';
			synth?.stop();
			cameraPreset = 'header';
			stageRef?.focusPreset('header');
		} else if (nextScope === 'heat_shield_only') {
			if (heatShield === 'none') heatShield = 'silver_metallic';
			synth?.stop();
			cameraPreset = 'engraving';
			stageRef?.focusPreset('engraving');
		} else {
			cameraPreset = 'side';
			stageRef?.focusPreset('side');
		}
	}

	function applySoundRecipe(recipe: SoundRecipe) {
		exhaustScope = 'full_assembly';
		exhaustTier = recipe.tier;
		headerType = recipe.headerType;
		headerFinish = recipe.headerFinish;
		silencerShape = recipe.silencerShape;
		silencerLengthCm = recipe.silencerLengthCm;
		silencerFinish = recipe.silencerFinish;
		endCapType = recipe.endCapType;
		endCapFinish = recipe.endCapFinish;
		baffleType = recipe.baffleType;
		heatShield = recipe.heatShield;
		dbKiller = recipe.dbKiller;
		exhaustUsage = recipe.usage;
		unifiedFinish = false;

		if (recipe.tier === 'full_system_racing' && inletMm < 50) {
			inletMm = 50;
		} else if (recipe.tier === 'standar_racing' && selectedBikePreset !== 'sport150' && selectedBikePreset !== 'sport250') {
			inletMm = 38;
		}
	}

	function applyChamberPreset(preset: ChamberPreset) {
		silencerShape = preset.shape;
		silencerLengthCm = preset.lengthCm;
		baffleType = preset.baffle;
		dbKiller = preset.dbKiller;
		exhaustUsage = preset.baffle === 'bor_boran' ? 'track_competition' : 'daily_street';
	}

	function applyTierSeries(next: ExhaustTier) {
		exhaustTier = next;
		if (next === 'standar_racing') {
			if (selectedBikePreset !== 'sport150' && selectedBikePreset !== 'sport250') {
				inletMm = 38;
			}
		} else if (inletMm < 50) {
			inletMm = 50;
		}
	}

	function applyBikePreset(id: string) {
		selectedBikePreset = id;
		const found = bikePresets.find((b) => b.id === id);
		if (!found) return;
		vehicleBrand = found.brand;
		vehicleModel = found.model;
		engineCc = found.cc;
		inletMm = exhaustTier === 'full_system_racing' ? Math.max(50, found.inletMm) : found.inletMm;
		bracketType = found.bracket;
	}

	function ensureSynth(): MotorcycleExhaustSynth {
		if (!synth) {
			synth = new MotorcycleExhaustSynth(
				{ parts, dbKiller, engineCc, material },
				(nextTelemetry) => {
					telemetry = nextTelemetry;
				}
			);
		}
		return synth;
	}

	function toggleEngineIgnition() {
		const engine = ensureSynth();
		if (engine.isRunning()) {
			cancelAnimationFrame(springRaf);
			gripPull = 0;
			engine.stop();
		} else {
			engine.start();
		}
	}

	function triggerQuickBlip() {
		const engine = ensureSynth();
		engine.blip(0.82);
		cancelAnimationFrame(springRaf);
		gripPull = 0.78;
		springReturnGrip();
	}

	function updatePullFromClientX(clientX: number) {
		if (!throttleTrackEl) return;
		const rect = throttleTrackEl.getBoundingClientRect();
		const pad = 28;
		const usable = Math.max(40, rect.width - pad * 2);
		const ratio = Math.max(0, Math.min(1, (clientX - (rect.left + pad)) / usable));
		gripPull = ratio;
		ensureSynth().setThrottle(ratio);
	}

	function springReturnGrip() {
		cancelAnimationFrame(springRaf);
		const step = () => {
			if (isPullingThrottle) return;
			gripPull *= 0.74;
			if (gripPull < 0.008) {
				gripPull = 0;
				return;
			}
			springRaf = requestAnimationFrame(step);
		};
		springRaf = requestAnimationFrame(step);
	}

	function onThrottlePointerDown(e: PointerEvent) {
		if (e.button !== 0 && e.pointerType === 'mouse') return;
		cancelAnimationFrame(springRaf);
		activeThrottlePointer = e.pointerId;
		isPullingThrottle = true;
		throttleTrackEl?.setPointerCapture(e.pointerId);
		updatePullFromClientX(e.clientX);
	}

	function onThrottlePointerMove(e: PointerEvent) {
		if (!isPullingThrottle || activeThrottlePointer !== e.pointerId) return;
		updatePullFromClientX(e.clientX);
	}

	function onThrottlePointerUp(e: PointerEvent) {
		if (activeThrottlePointer !== e.pointerId) return;
		if (throttleTrackEl?.hasPointerCapture(e.pointerId)) {
			throttleTrackEl.releasePointerCapture(e.pointerId);
		}
		activeThrottlePointer = null;
		isPullingThrottle = false;
		synth?.setThrottle(0);
		springReturnGrip();
	}

	function onThrottleKeyDown(e: KeyboardEvent) {
		if (e.key === ' ' || e.key === 'ArrowRight' || e.key === 'ArrowUp') {
			e.preventDefault();
			cancelAnimationFrame(springRaf);
			isPullingThrottle = true;
			const next = e.key === ' ' ? 0.88 : Math.min(1, gripPull + 0.18);
			gripPull = next;
			ensureSynth().setThrottle(next);
		} else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') {
			e.preventDefault();
			const next = Math.max(0, gripPull - 0.18);
			gripPull = next;
			ensureSynth().setThrottle(next);
		} else if (e.key === 'Escape') {
			isPullingThrottle = false;
			gripPull = 0;
			synth?.stop();
		}
	}

	function onThrottleKeyUp(e: KeyboardEvent) {
		if (e.key === ' ' || e.key === 'ArrowRight' || e.key === 'ArrowUp') {
			isPullingThrottle = false;
			synth?.setThrottle(0);
			springReturnGrip();
		}
	}

	function resetDraft() {
		synth?.stop();
		exhaustScope = 'full_assembly';
		lastPartScope = 'silencer_only';
		exhaustTier = 'standar_racing';
		selectedBikePreset = 'vario160';
		vehicleBrand = 'Honda';
		vehicleModel = 'Vario 160';
		vehicleYear = 2024;
		engineCc = 160;
		inletMm = 38;
		material = 'stainless_304';
		dbKiller = true;
		exhaustUsage = 'daily_street';
		qty = 1;
		packagingType = 'plain';
		optionalWoodCrating = false;
		engravingText = 'MAKER.ID';
		notes = '';
		unifiedFinish = false;
		globalFinish = 'black_matte';
		headerType = 'bending_standard';
		headerFinish = 'silver_metallic';
		silencerShape = 'round';
		silencerLengthCm = 35;
		silencerFinish = 'black_matte';
		endCapType = 'copy_cms';
		endCapFinish = 'silver_metallic';
		baffleType = 'sarangan_full';
		heatShield = 'silver_metallic';
		bracketType = 'matic_arm';
		cameraPreset = 'side';
		activeTab = 'sound';
		try {
			localStorage.removeItem(DRAFT_KEY);
		} catch {
			// Ignore storage denial
		}
		draftSavedAt = '';
	}

	function scopeLabel(s: ExhaustScope): string {
		if (s === 'silencer_only') return isEn ? 'Custom Part: Silencer Only' : 'Custom Part: Silincer Saja';
		if (s === 'header_only') return isEn ? 'Custom Part: Header Pipe Only' : 'Custom Part: Leher Angsa Saja';
		if (s === 'heat_shield_only') return isEn ? 'Custom Part: Heat Shield Only' : 'Custom Part: Tameng Knalpot Saja';
		return isEn ? 'Complete Custom Exhaust' : 'Rakitan Knalpot Utuh';
	}

	function packagingLabel(p: PackagingType): string {
		if (p === 'maker_branded') return isEn ? 'maker.id Standard Branding' : 'Branding maker.id';
		if (p === 'custom_branded') return isEn ? 'Custom Client Branding' : 'Custom Branding Logo Klien';
		return isEn ? 'Plain Unbranded Packaging' : 'Polos Tanpa Merek';
	}

	function finishLabel(id: ExhaustFinish): string {
		const found = finishOptions.find((f) => f.id === id);
		if (!found) return id;
		return isEn ? found.labelEn : found.labelId;
	}

	function openSummary() {
		synth?.setThrottle(0);
		gripPull = 0;
		submittedTicketRef = '';
		copiedBrief = false;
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
				requires_wood_crating: useWoodCrating,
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

	function submitProofingRequest() {
		const stamp = Date.now().toString(36).slice(-5).toUpperCase();
		const prefix = exhaustScope === 'full_assembly' ? 'EXH' : 'PRT';
		submittedTicketRef = `MKR-${prefix}-${stamp}`;
	}

	async function copyOrderSummary() {
		const finalTotal = formatIdr(serverEstimate ? serverEstimate.total_idr : estimatedTotalIdr);
		const summaryLines = [
			`maker.id · ${scopeLabel(exhaustScope)}`,
			submittedTicketRef ? `Ref: ${submittedTicketRef}` : '',
			`Motor: ${briefPayload.vehicle_brand} ${briefPayload.vehicle_model} (${briefPayload.vehicle_year}, ${briefPayload.engine_cc} cc, inlet ${briefPayload.inlet_mm} mm)`,
			`Karakter suara: ${isEn ? acoustics.summaryEn : acoustics.summaryId}`,
			`Kemasan: ${packagingLabel(packagingType)}`,
			`Jumlah: ${safeQty} unit · Estimasi total: ${finalTotal}`
		]
			.filter(Boolean)
			.join('\n');

		try {
			await navigator.clipboard.writeText(summaryLines);
			copiedBrief = true;
		} catch {
			copiedBrief = false;
		}
	}

	onMount(() => {
		try {
			const raw = localStorage.getItem(DRAFT_KEY);
			if (raw) {
				const parsed = JSON.parse(raw) as Record<string, unknown>;
				if (
					parsed.exhaustScope === 'full_assembly' ||
					parsed.exhaustScope === 'silencer_only' ||
					parsed.exhaustScope === 'header_only' ||
					parsed.exhaustScope === 'heat_shield_only'
				) {
					exhaustScope = parsed.exhaustScope;
					if (parsed.exhaustScope !== 'full_assembly') {
						lastPartScope = parsed.exhaustScope;
						activeTab = 'parts';
					}
				}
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
				if (typeof parsed.optionalWoodCrating === 'boolean') {
					optionalWoodCrating = parsed.optionalWoodCrating;
				}
				if (typeof parsed.engravingText === 'string') engravingText = parsed.engravingText;
				if (typeof parsed.notes === 'string') notes = parsed.notes;
				if (typeof parsed.unifiedFinish === 'boolean') unifiedFinish = parsed.unifiedFinish;
				if (typeof parsed.globalFinish === 'string')
					globalFinish = parsed.globalFinish as ExhaustFinish;
				if (typeof parsed.headerType === 'string') headerType = parsed.headerType as HeaderType;
				if (typeof parsed.headerFinish === 'string')
					headerFinish = parsed.headerFinish as ExhaustFinish;
				if (typeof parsed.silencerShape === 'string')
					silencerShape = parsed.silencerShape as SilencerShape;
				if (typeof parsed.silencerLengthCm === 'number')
					silencerLengthCm = parsed.silencerLengthCm;
				if (typeof parsed.silencerFinish === 'string')
					silencerFinish = parsed.silencerFinish as ExhaustFinish;
				if (typeof parsed.endCapType === 'string') endCapType = parsed.endCapType as EndCapType;
				if (typeof parsed.endCapFinish === 'string')
					endCapFinish = parsed.endCapFinish as ExhaustFinish;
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
				if (typeof parsed.bracketType === 'string')
					bracketType = parsed.bracketType as BracketType;
			}
		} catch {
			// Ignore malformed draft
		}
		draftLoaded = true;
		return () => {
			cancelAnimationFrame(springRaf);
			estimateAbort?.abort();
			synth?.stop();
		};
	});

	$effect(() => {
		const snapshot = {
			exhaustScope,
			exhaustTier,
			selectedBikePreset,
			vehicleBrand,
			vehicleModel,
			vehicleYear,
			engineCc,
			inletMm,
			material,
			dbKiller,
			exhaustUsage,
			qty,
			packagingType,
			optionalWoodCrating,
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
			// Ignore storage quota errors
		}
	});
</script>

<div class="space-y-6">
	<div class="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="font-display text-2xl font-bold tracking-[-0.03em] text-ink sm:text-3xl">
				{isEn ? 'Sound-Driven Custom Exhaust' : 'Perakit Knalpot Custom'}
				<span class="inline-block rounded-lg bg-accent px-2.5 py-0.5 text-accent-ink">
					{isEn ? '& Modular Parts' : '& Part Modular'}
				</span>
			</h1>
			<p class="mt-1.5 max-w-[65ch] text-base text-ink-muted">
				{isEn
					? 'Pick a target exhaust sound recipe and combine modular parts, or order standalone custom components.'
					: 'Pilih resep part menuju karakter suara incaranmu, rakit komponen utuh, atau pesan custom part eceran.'}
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
				class="cursor-pointer rounded-full border border-border bg-surface px-3.5 py-1.5 text-sm font-semibold text-ink transition-[border-color,color] duration-150 hover:border-ink"
			>
				{isEn ? 'Reset' : 'Reset draf'}
			</button>
		</div>
	</div>

	<div class="grid items-start gap-8 lg:grid-cols-12">
		<!-- Left column: 3D viewport + Angled Technical Spec Strip + Obsidian Twist-Throttle Cockpit -->
		<div class="space-y-4 lg:sticky lg:top-20 lg:col-span-7">
			<ExhaustStage3D
				bind:this={stageRef}
				{parts}
				{dbKiller}
				{engravingText}
				{inletMm}
				theme={preferences.theme}
				lang={preferences.lang}
				{cameraPreset}
				engineRunning={telemetry.running}
				rpmNormalized={telemetry.rpmNormalized}
			/>

			<div class="flex flex-wrap items-center justify-between gap-3">
				<div
					role="group"
					aria-label={isEn ? 'Camera angle' : 'Sudut kamera'}
					class="inline-flex rounded-full border border-border bg-surface p-1"
				>
					{#each [
						{ id: 'side', idLabel: 'Samping', enLabel: 'Side', show: true },
						{
							id: 'header',
							idLabel: 'Leher',
							enLabel: 'Header',
							show: exhaustScope === 'full_assembly' || exhaustScope === 'header_only'
						},
						{
							id: 'engraving',
							idLabel: 'Tameng & grafir',
							enLabel: 'Shield & laser',
							show: engravingApplicable || exhaustScope === 'heat_shield_only'
						},
						{
							id: 'rear',
							idLabel: 'Moncong & dB',
							enLabel: 'Outlet & dB',
							show: exhaustScope === 'full_assembly' || exhaustScope === 'silencer_only'
						}
					].filter((v) => v.show) as view}
						<button
							type="button"
							aria-pressed={cameraPreset === view.id}
							onclick={() => {
								const next = view.id as ExhaustCameraPreset;
								cameraPreset = next;
								stageRef?.focusPreset(next);
							}}
							class="cursor-pointer rounded-full px-3.5 py-1.5 text-sm font-semibold transition-[background-color,color] duration-150 {cameraPreset ===
							view.id
								? 'bg-obsidian text-accent'
								: 'text-ink-muted hover:text-ink'}"
						>
							{isEn ? view.enLabel : view.idLabel}
						</button>
					{/each}
				</div>

				<div class="font-display text-sm font-bold text-ink">
					{scopeLabel(exhaustScope)}
				</div>
			</div>

			<!-- Angled Technical Specification Bar inspired by hardware reference sheet -->
			<div class="overflow-hidden rounded-2xl border border-border bg-surface sm:grid sm:grid-cols-12">
				<div class="spec-angled-cap flex flex-col justify-center bg-obsidian px-4 py-3 text-obsidian-ink sm:col-span-3 sm:pr-6">
					<span class="font-display text-sm font-bold leading-tight">
						{isEn ? 'Technical Spec' : 'Spesifikasi Aktif'}
					</span>
					<span aria-hidden="true" class="mt-1.5 h-0.5 w-7 bg-accent"></span>
				</div>

				<div class="grid grid-cols-3 divide-x divide-border px-2 py-2.5 text-sm sm:col-span-9">
					<div class="px-2.5">
						<div class="text-ink-muted">{isEn ? 'Fitment' : 'Motor & inlet'}</div>
						<div class="mt-0.5 truncate font-display font-bold text-ink tabular-nums">
							{vehicleModel} · {inletMm}mm
						</div>
					</div>
					<div class="px-2.5">
						<div class="text-ink-muted">{isEn ? 'Core build' : 'Konstruksi'}</div>
						<div class="mt-0.5 truncate font-display font-bold text-ink tabular-nums">
							{#if exhaustScope === 'header_only'}
								{parts.header_type === 'pie_cut_tig' ? 'Pie-Cut TIG' : 'Bending PNP'}
							{:else if exhaustScope === 'heat_shield_only'}
								{parts.heat_shield === 'oem_cover' ? 'OEM Cover' : 'Laser-Cut'}
							{:else}
								{silencerLengthCm}cm · {baffleType === 'sarangan_full' ? 'Full' : baffleType === 'sarteng' ? 'Sarteng' : 'Bor'}
							{/if}
						</div>
					</div>
					<div class="px-2.5">
						<div class="text-ink-muted">{isEn ? 'Output' : 'Level suara'}</div>
						<div class="mt-0.5 truncate font-display font-bold text-ink tabular-nums">
							{canSimulateSound ? `~${acoustics.cruiseDb} dBA` : finishLabel(parts.header_finish)}
						</div>
					</div>
				</div>
			</div>

			<!-- Jet-Black Obsidian Twist-Throttle Cockpit + Live Acoustic DNA -->
			<div class="space-y-4 rounded-2xl border border-obsidian-border bg-obsidian p-4 text-obsidian-ink sm:p-5">
				{#if canSimulateSound}
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div class="flex items-center gap-2.5">
							<button
								type="button"
								aria-pressed={telemetry.running}
								onclick={toggleEngineIgnition}
								class="inline-flex cursor-pointer items-center gap-2 rounded-full border px-4 py-2 text-sm font-semibold transition-[background-color,border-color,color] duration-150 {telemetry.running
									? 'border-accent bg-accent text-accent-ink'
									: 'border-obsidian-border bg-obsidian-alt text-obsidian-ink hover:border-accent'}"
							>
								<span
									aria-hidden="true"
									class="h-2.5 w-2.5 rounded-full {telemetry.running
										? 'bg-obsidian'
										: 'bg-accent shadow-[0_0_8px_var(--color-accent)]'}"
								></span>
								<span>
									{telemetry.running
										? isEn
											? 'Stop engine'
											: 'Matikan mesin'
										: isEn
											? 'Start engine idle'
											: 'Starter mesin'}
								</span>
							</button>

							<button
								type="button"
								onclick={triggerQuickBlip}
								class="cursor-pointer rounded-full border border-obsidian-border bg-obsidian-alt px-3.5 py-2 text-sm font-medium text-obsidian-ink transition-[border-color,color] duration-150 hover:border-accent hover:text-accent"
							>
								{isEn ? 'Quick blip' : 'Blayer cepat'}
							</button>
						</div>

						<div class="flex items-baseline gap-4 font-display text-sm tabular-nums">
							<div>
								<span class="text-obsidian-muted">RPM </span>
								<span class="text-lg font-bold text-accent">
									{telemetry.running ? telemetry.rpm.toLocaleString('id-ID') : '0'}
								</span>
							</div>
							<div>
								<span class="text-obsidian-muted">Gas </span>
								<span class="font-bold text-obsidian-ink">
									{Math.round(Math.max(gripPull, telemetry.throttle) * 100)}%
								</span>
							</div>
							<div>
								<span class="font-bold {telemetry.isLimiter ? 'text-danger' : 'text-obsidian-ink'}">
									{telemetry.running ? `~${telemetry.liveDb} dBA` : `~${acoustics.cruiseDb} dBA`}
								</span>
							</div>
						</div>
					</div>

					<!-- 20-segment live Electric Lime RPM tachometer strip -->
					<div
						aria-hidden="true"
						class="grid grid-cols-20 gap-1"
					>
						{#each Array.from({ length: 20 }, (_, idx) => idx) as segIdx}
							{@const threshold = (segIdx + 1) / 20}
							{@const active = telemetry.running && Math.max(0.06, telemetry.rpmNormalized) >= threshold}
							{@const isRedZone = segIdx >= 17}
							{@const isMidZone = segIdx >= 13 && segIdx < 17}
							<span
								class="h-2 rounded-xs transition-[background-color,opacity] duration-100 {active
									? isRedZone
										? 'bg-danger'
										: isMidZone
											? 'bg-warn'
											: 'bg-accent'
									: 'bg-obsidian-alt'}"
							></span>
						{/each}
					</div>

					<!-- Tactile Twist-Throttle Handlebar Sleeve -->
					<div>
						<div
							bind:this={throttleTrackEl}
							role="slider"
							tabindex="0"
							aria-label={isEn
								? 'Motorcycle twist throttle grip. Drag right and hold to rev engine, release to snap back to idle.'
								: 'Selongsong gas motor. Tarik dan tahan ke kanan untuk buka gas, lepas untuk kembali langsam.'}
							aria-valuemin={0}
							aria-valuemax={100}
							aria-valuenow={Math.round(gripPull * 100)}
							aria-valuetext={`${Math.round(gripPull * 100)}% gas, ${telemetry.rpm} RPM`}
							onpointerdown={onThrottlePointerDown}
							onpointermove={onThrottlePointerMove}
							onpointerup={onThrottlePointerUp}
							onpointercancel={onThrottlePointerUp}
							onkeydown={onThrottleKeyDown}
							onkeyup={onThrottleKeyUp}
							class="relative h-15 w-full cursor-grab overflow-hidden rounded-xl border border-obsidian-border bg-obsidian-alt select-none touch-none focus-visible:outline-2 focus-visible:outline-accent {isPullingThrottle
								? 'cursor-grabbing border-accent'
								: ''}"
						>
							<!-- Active Electric Lime throttle tension fill -->
							<div
								aria-hidden="true"
								class="pointer-events-none absolute inset-y-0 left-0 bg-accent/20 transition-[opacity] duration-150"
								style:width={`${Math.max(12, gripPull * 100)}%`}
								style:opacity={gripPull > 0.01 || telemetry.running ? 1 : 0.35}
							></div>

							<!-- Handlebar guide ticks -->
							<div
								aria-hidden="true"
								class="pointer-events-none absolute inset-x-6 inset-y-0 flex items-center justify-between text-sm text-obsidian-muted tabular-nums"
							>
								<span>{isEn ? 'Idle' : 'Langsam'}</span>
								<span class="hidden sm:inline">
									{isPullingThrottle
										? telemetry.isLimiter
											? isEn
												? 'Rev limiter cut!'
												: 'Limiter puncak!'
											: isEn
												? 'Hold or release to hear decel burble'
												: 'Tahan putaran atau lepas untuk efek blebek'
										: isEn
											? 'Pull & hold throttle grip ->'
											: 'Tarik & tahan selongsong gas ->'}
								</span>
								<span class="font-semibold text-accent">{isEn ? 'Full gas' : 'Gas pol'}</span>
							</div>

							<!-- Sliding & rotating ribbed motorcycle rubber throttle sleeve -->
							<div
								aria-hidden="true"
								class="pointer-events-none absolute top-1.5 bottom-1.5 flex w-24 items-center justify-between rounded-lg border border-accent/60 bg-obsidian px-2.5 text-obsidian-ink shadow-sm"
								style:left={`calc(${gripPull} * (100% - 6.75rem) + 0.375rem)`}
							>
								<span class="h-7 w-1 rounded-full bg-accent"></span>
								<div
									class="flex flex-1 flex-col justify-center gap-1 px-2"
									style:transform={`translateY(${((gripPull * 18) % 6) - 3}px)`}
								>
									<span class="h-0.5 w-full rounded-full bg-obsidian-ink/35"></span>
									<span class="h-0.5 w-full rounded-full bg-accent/80"></span>
									<span class="h-0.5 w-full rounded-full bg-obsidian-ink/35"></span>
									<span class="h-0.5 w-full rounded-full bg-obsidian-ink/60"></span>
								</div>
								<span class="font-display text-sm font-bold text-accent tabular-nums">
									{Math.round(gripPull * 100)}%
								</span>
							</div>
						</div>

						<p class="mt-2 text-sm text-obsidian-muted">
							{#if telemetry.isOverrun}
								<span class="font-medium text-accent">
									{isEn
										? 'Deceleration overrun active: unburned gas burble in pipe.'
										: 'Efek lepas gas aktif: suara blebek dan kompresi balik di pipa.'}
								</span>
							{:else}
								{isEn
									? 'Tip: leave engine idling while changing baffle, barrel length, or dB killer to hear live tone differences.'
									: 'Tips: biarkan mesin menyala langsam sambil mengganti sarangan, panjang tabung, atau dB killer untuk mendengar perubahan suara secara langsung.'}
							{/if}
						</p>
					</div>

					<!-- Live Acoustic DNA Meters derived from chosen parts -->
					<div class="space-y-2.5 border-t border-obsidian-border pt-4">
						<div class="flex flex-wrap items-baseline justify-between gap-2">
							<span class="font-display text-sm font-bold text-obsidian-ink">
								{isEn ? 'Acoustic character from selected parts' : 'Karakter suara dari kombinasi part'}
							</span>
							<span class="text-sm font-medium text-accent">
								{acoustics.streetFriendly
									? isEn
										? 'Daily street friendly'
										: 'Ramah harian jalan raya'
									: isEn
										? 'Closed-circuit / track tone'
										: 'Karakter sirkuit / kompetisi'}
							</span>
						</div>

						<p class="text-sm text-obsidian-muted">
							{isEn ? acoustics.summaryEn : acoustics.summaryId}
						</p>

						<div class="grid gap-3 pt-1 sm:grid-cols-3">
							<div>
								<div class="flex justify-between text-sm">
									<span class="text-obsidian-muted">{isEn ? 'Deep bass' : 'Bass bawah'}</span>
									<span class="font-display font-bold text-obsidian-ink tabular-nums">{acoustics.bassPct}%</span>
								</div>
								<div class="mt-1 h-1.5 overflow-hidden rounded-full bg-obsidian-alt">
									<div
										class="h-full rounded-full bg-obsidian-ink transition-[width] duration-200"
										style:width={`${acoustics.bassPct}%`}
									></div>
								</div>
							</div>

							<div>
								<div class="flex justify-between text-sm">
									<span class="text-obsidian-muted">{isEn ? 'Mid punch' : 'Padat tengah'}</span>
									<span class="font-display font-bold text-obsidian-ink tabular-nums">{acoustics.midPunchPct}%</span>
								</div>
								<div class="mt-1 h-1.5 overflow-hidden rounded-full bg-obsidian-alt">
									<div
										class="h-full rounded-full bg-accent/85 transition-[width] duration-200"
										style:width={`${acoustics.midPunchPct}%`}
									></div>
								</div>
							</div>

							<div>
								<div class="flex justify-between text-sm">
									<span class="text-obsidian-muted">{isEn ? 'High-rev bark' : 'Garing atas'}</span>
									<span class="font-display font-bold text-accent tabular-nums">{acoustics.highCrispPct}%</span>
								</div>
								<div class="mt-1 h-1.5 overflow-hidden rounded-full bg-obsidian-alt">
									<div
										class="h-full rounded-full bg-accent transition-[width] duration-200"
										style:width={`${acoustics.highCrispPct}%`}
									></div>
								</div>
							</div>
						</div>
					</div>
				{:else}
					<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
						<div>
							<div class="font-display text-base font-bold text-obsidian-ink">
								{exhaustScope === 'header_only'
									? isEn
										? 'Standalone Header Pipe Preview'
										: 'Pratinjau Khusus Leher Angsa (Header)'
									: isEn
										? 'Standalone Custom Heat Shield Preview'
										: 'Pratinjau Khusus Tameng Knalpot Custom'}
							</div>
							<p class="mt-0.5 text-sm text-obsidian-muted">
								{isEn
									? '3D stage is isolating your selected component. Switch to Complete Exhaust or Silencer Only to test the twist-throttle sound simulator.'
									: 'Panggung 3D sedang menampilkan komponen tunggal pilihanmu. Pindah ke Knalpot Utuh atau Silincer Saja bila ingin menguji simulasi tarik gas.'}
							</p>
						</div>
						<button
							type="button"
							onclick={() => selectStandalonePart('silencer_only')}
							class="shrink-0 cursor-pointer rounded-full bg-accent px-4 py-2 text-sm font-semibold text-accent-ink transition-[background-color] duration-150 hover:bg-accent-hover"
						>
							{isEn ? 'Test silencer sound ->' : 'Uji di silincer ->'}
						</button>
					</div>
				{/if}
			</div>
		</div>

		<!-- Right column: Sound-driven builder + Part-only customizer + Price summary -->
		<form
			onsubmit={(e) => {
				e.preventDefault();
				openSummary();
			}}
			class="space-y-5 rounded-2xl border border-border bg-surface p-5 sm:p-6 lg:col-span-5"
		>
			<!-- Top mode selector: Complete Sound-Driven Exhaust vs Standalone Custom Part -->
			<div class="space-y-3">
				<span class="block font-display text-sm font-bold text-ink">
					{isEn ? 'Order mode' : 'Mode pemesanan'}
				</span>
				<div
					role="group"
					aria-label={isEn ? 'Select complete exhaust or standalone part' : 'Pilih knalpot utuh atau custom part saja'}
					class="grid grid-cols-2 rounded-xl border border-border bg-surface-alt p-1"
				>
					<button
						type="button"
						aria-pressed={!isPartOnlyMode}
						onclick={() => setOrderMode('full')}
						class="cursor-pointer rounded-lg px-3 py-2 text-left transition-[background-color,color] duration-150 {!isPartOnlyMode
							? 'bg-obsidian text-obsidian-ink shadow-xs'
							: 'text-ink-muted hover:text-ink'}"
					>
						<div class="font-display text-sm font-bold {!isPartOnlyMode ? 'text-accent' : ''}">
							{isEn ? 'Complete Exhaust' : 'Knalpot Utuh'}
						</div>
						<div class="text-sm {!isPartOnlyMode ? 'text-obsidian-muted' : 'text-ink-muted'}">
							{isEn ? 'Build by target sound' : 'Rakit dari resep suara'}
						</div>
					</button>

					<button
						type="button"
						aria-pressed={isPartOnlyMode}
						onclick={() => setOrderMode('part_only')}
						class="cursor-pointer rounded-lg px-3 py-2 text-left transition-[background-color,color] duration-150 {isPartOnlyMode
							? 'bg-obsidian text-obsidian-ink shadow-xs'
							: 'text-ink-muted hover:text-ink'}"
					>
						<div class="font-display text-sm font-bold {isPartOnlyMode ? 'text-accent' : ''}">
							{isEn ? 'Custom Part Only' : 'Custom Part Saja'}
						</div>
						<div class="text-sm {isPartOnlyMode ? 'text-obsidian-muted' : 'text-ink-muted'}">
							{isEn ? 'Silencer, header, or shield' : 'Silincer, leher, atau tameng'}
						</div>
					</button>
				</div>

				{#if isPartOnlyMode}
					<div>
						<span class="block text-sm font-medium text-ink">
							{isEn ? 'Choose component to customize' : 'Pilih bagian part yang ingin dipesan'}
						</span>
						<div
							role="group"
							aria-label={isEn ? 'Standalone exhaust component' : 'Komponen knalpot eceran'}
							class="mt-1.5 grid grid-cols-3 rounded-xl border border-border bg-surface-alt p-1"
						>
							{#each [
								{ id: 'silencer_only', idLabel: 'Silincer saja', enLabel: 'Silencer' },
								{ id: 'header_only', idLabel: 'Leher saja', enLabel: 'Header pipe' },
								{ id: 'heat_shield_only', idLabel: 'Tameng saja', enLabel: 'Heat shield' }
							] as item}
								<button
									type="button"
									aria-pressed={exhaustScope === item.id}
									onclick={() => selectStandalonePart(item.id as StandalonePartScope)}
									class="cursor-pointer rounded-lg px-2 py-2 text-sm font-semibold transition-[background-color,color] duration-150 {exhaustScope ===
									item.id
										? 'bg-obsidian text-accent shadow-xs'
										: 'text-ink-muted hover:text-ink'}"
								>
									{isEn ? item.enLabel : item.idLabel}
								</button>
							{/each}
						</div>
					</div>
				{/if}

				<div>
					<label for="quick-bike" class="block text-sm font-medium text-ink">
						{isEn ? 'Motorcycle fitment preset (PNP)' : 'Preset motor populer (PNP)'}
					</label>
					<select
						id="quick-bike"
						value={selectedBikePreset}
						onchange={(e) => applyBikePreset((e.currentTarget as HTMLSelectElement).value)}
						class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
					>
						{#each bikePresets as bike}
							<option value={bike.id}>
								{bike.brand} {bike.label} ({bike.cc} cc · inlet {bike.inletMm} mm)
							</option>
						{/each}
					</select>
				</div>
			</div>

			<!-- Workflow Tabs -->
			{#if !isPartOnlyMode}
				<div
					role="tablist"
					aria-label={isEn ? 'Exhaust build steps' : 'Tahap perakitan knalpot'}
					class="grid grid-cols-3 rounded-full border border-border bg-surface-alt p-1"
				>
					{#each [
						{ id: 'sound', idLabel: 'Target suara', enLabel: 'Target sound' },
						{ id: 'parts', idLabel: 'Racik part', enLabel: 'Mix parts' },
						{ id: 'specs', idLabel: 'Motor & kemas', enLabel: 'Fit & pack' }
					] as tab}
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === tab.id}
							onclick={() => (activeTab = tab.id as 'sound' | 'parts' | 'specs')}
							class="cursor-pointer rounded-full px-2 py-2 text-sm font-semibold transition-[background-color,color] duration-150 {activeTab ===
							tab.id
								? 'bg-obsidian text-accent shadow-xs'
								: 'text-ink-muted hover:text-ink'}"
						>
							{isEn ? tab.enLabel : tab.idLabel}
						</button>
					{/each}
				</div>
			{:else}
				<div
					role="tablist"
					aria-label={isEn ? 'Part customization steps' : 'Tahap kustomisasi part'}
					class="grid grid-cols-2 rounded-full border border-border bg-surface-alt p-1"
				>
					{#each [
						{ id: 'parts', idLabel: 'Spesifikasi part', enLabel: 'Part specs' },
						{ id: 'specs', idLabel: 'Motor & kemas', enLabel: 'Fit & pack' }
					] as tab}
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === tab.id}
							onclick={() => (activeTab = tab.id as 'parts' | 'specs')}
							class="cursor-pointer rounded-full px-2 py-2 text-sm font-semibold transition-[background-color,color] duration-150 {activeTab ===
							tab.id
								? 'bg-obsidian text-accent shadow-xs'
								: 'text-ink-muted hover:text-ink'}"
						>
							{isEn ? tab.enLabel : tab.idLabel}
						</button>
					{/each}
				</div>
			{/if}

			<!-- TAB 1: SOUND-GOAL PRESET RECIPES (Full Assembly Mode) -->
			{#if !isPartOnlyMode && activeTab === 'sound'}
				<div class="space-y-4">
					<div>
						<div class="flex items-baseline justify-between gap-2">
							<span class="font-display text-sm font-bold text-ink">
								{isEn ? 'Choose target sound recipe' : 'Pilih resep suara awal'}
							</span>
							{#if activeRecipeId === 'custom'}
								<span class="text-sm font-semibold text-accent-strong">
									{isEn ? 'Custom mixed parts' : 'Kombinasi part kustom'}
								</span>
							{/if}
						</div>
						<p class="mt-0.5 text-sm text-ink-muted">
							{isEn
								? 'Each preset combines matching header, barrel volume, baffle core, and tip. Fine-tune any part in Mix parts.'
								: 'Setiap resep menggabungkan leher, panjang tabung, sarangan, dan moncong yang selaras. Kamu tetap bebas memodifikasi tiap part di tab Racik part.'}
						</p>

						<div
							role="radiogroup"
							aria-label={isEn ? 'Target sound recipes' : 'Resep karakter suara'}
							class="mt-3 grid gap-2.5"
						>
							{#each soundRecipes as recipe}
								{@const selected = activeRecipeId === recipe.id}
								<button
									type="button"
									role="radio"
									aria-checked={selected}
									onclick={() => applySoundRecipe(recipe)}
									class="cursor-pointer rounded-xl border p-3.5 text-left transition-[border-color,background-color] duration-150 {selected
										? 'border-accent-border bg-accent-soft'
										: 'border-border bg-surface hover:border-ink-muted'}"
								>
									<div class="flex items-baseline justify-between gap-2">
										<span class="text-base font-semibold text-ink">
											{isEn ? recipe.titleEn : recipe.titleId}
										</span>
										<span class="text-sm font-medium text-ink-muted">
											{recipe.tier === 'standar_racing' ? 'Standar Racing' : 'Full System TIG'}
										</span>
									</div>
									<p class="mt-1 text-sm text-ink">
										{isEn ? recipe.soundGoalEn : recipe.soundGoalId}
									</p>
									<p class="mt-1 text-sm text-ink-muted">
										{isEn ? recipe.recipeComboEn : recipe.recipeComboId}
									</p>
								</button>
							{/each}
						</div>
					</div>

					<div class="flex items-center justify-between rounded-xl bg-surface-alt px-4 py-3">
						<div>
							<label for="db-killer-sound" class="block text-sm font-medium text-ink">
								{isEn ? 'Removable dB killer installed' : 'Pasang dB killer lepas-pasang'}
							</label>
							<span class="text-sm text-ink-muted">
								{isEn ? 'Reduces top-end rasp by ~4 dBA.' : 'Meredam suara pecah atas sekitar 4 dBA.'}
							</span>
						</div>
						<input
							id="db-killer-sound"
							type="checkbox"
							bind:checked={dbKiller}
							class="h-5 w-5 cursor-pointer accent-accent"
						/>
					</div>

					<div>
						<label for="laser-text-sound" class="block text-sm font-medium text-ink">
							{isEn
								? 'Custom laser engraving text (+Rp50.000, optional)'
								: 'Teks grafir laser di knalpot (+Rp50.000, opsional)'}
						</label>
						<input
							id="laser-text-sound"
							bind:value={engravingText}
							maxlength="26"
							onfocus={() => {
								cameraPreset = 'engraving';
								stageRef?.focusPreset('engraving');
							}}
							placeholder={isEn ? 'Example: GARAGE 07' : 'Contoh: GARAGE 07'}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						/>
					</div>

					<button
						type="button"
						onclick={() => (activeTab = 'parts')}
						class="w-full cursor-pointer rounded-xl border border-border bg-surface-alt px-4 py-2.5 text-sm font-semibold text-ink transition-[border-color] duration-150 hover:border-ink-muted"
					>
						{isEn
							? 'Customize individual parts & colors ->'
							: 'Modifikasi gabungan part & warna ->'}
					</button>
				</div>

			<!-- TAB 2: MODULAR PART COMBINER (Full Assembly OR Standalone Part Specs) -->
			{:else if activeTab === 'parts'}
				<div class="space-y-5">
					{#if exhaustScope !== 'heat_shield_only'}
						<div>
							<span class="block text-sm font-medium text-ink">
								{isEn ? 'Construction series' : 'Kelas konstruksi bahan'}
							</span>
							<div
								role="group"
								aria-label={isEn ? 'Construction tier' : 'Kelas konstruksi'}
								class="mt-1.5 grid grid-cols-2 rounded-xl border border-border bg-surface-alt p-1"
							>
								<button
									type="button"
									aria-pressed={exhaustTier === 'standar_racing'}
									onclick={() => applyTierSeries('standar_racing')}
									class="cursor-pointer rounded-lg px-2.5 py-2 text-left text-sm font-medium transition-[background-color,color] duration-150 {exhaustTier ===
									'standar_racing'
										? 'bg-surface text-ink shadow-xs'
										: 'text-ink-muted hover:text-ink'}"
								>
									Standar Racing
								</button>
								<button
									type="button"
									aria-pressed={exhaustTier === 'full_system_racing'}
									onclick={() => applyTierSeries('full_system_racing')}
									class="cursor-pointer rounded-lg px-2.5 py-2 text-left text-sm font-medium transition-[background-color,color] duration-150 {exhaustTier ===
									'full_system_racing'
										? 'bg-surface text-ink shadow-xs'
										: 'text-ink-muted hover:text-ink'}"
								>
									Full System / Pro TIG
								</button>
							</div>
						</div>
					{/if}

					<!-- HEADER MODULE (Shown in Full Assembly and Header Only) -->
					{#if exhaustScope === 'full_assembly' || exhaustScope === 'header_only'}
						<div>
							<label for="header-type" class="block text-sm font-medium text-ink">
								{isEn ? 'Header / swan-neck preset' : 'Modul leher angsa (header)'}
							</label>
							<select
								id="header-type"
								bind:value={headerType}
								onchange={() => {
									if (exhaustScope === 'header_only') {
										cameraPreset = 'header';
										stageRef?.focusPreset('header');
									}
								}}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							>
								<option value="bending_standard">
									{exhaustScope === 'header_only'
										? isEn
											? 'Smooth CNC mandrel bend PNP'
											: 'Leher bending mulus PNP (aliran harian stabil)'
										: exhaustTier === 'standar_racing'
											? isEn
												? 'Smooth bent PNP header (included)'
												: 'Leher bending mulus PNP (termasuk)'
											: isEn
												? 'Smooth bent header (+Rp220.000)'
												: 'Leher bending mulus (+Rp220.000)'}
								</option>
								<option value="pie_cut_tig">
									{exhaustScope === 'header_only'
										? isEn
											? 'Pie-Cut TIG lobster-weld header'
											: 'Leher cacing las TIG pie-cut (respons RPM atas)'
										: exhaustTier === 'standar_racing'
											? isEn
												? 'Pie-Cut TIG welded header (+Rp240.000)'
												: 'Leher cacing las TIG pie-cut (+Rp240.000)'
											: isEn
												? 'Pie-Cut TIG welded header (+Rp380.000)'
												: 'Leher cacing las TIG pie-cut (+Rp380.000)'}
								</option>
							</select>
						</div>
					{/if}

					<!-- SILENCER & ACOUSTIC CHAMBER MODULE (Shown in Full Assembly and Silencer Only) -->
					{#if exhaustScope === 'full_assembly' || exhaustScope === 'silencer_only'}
						<div class="space-y-4 border-t border-border pt-4">
							<div>
								<span class="block text-sm font-semibold text-ink">
									{isEn ? 'Quick acoustic chamber module' : 'Preset modul tabung & sarangan'}
								</span>
								<div class="mt-2 grid gap-2 sm:grid-cols-3">
									{#each chamberPresets as cp}
										{@const isChamberMatch =
											silencerShape === cp.shape &&
											silencerLengthCm === cp.lengthCm &&
											baffleType === cp.baffle &&
											dbKiller === cp.dbKiller}
										<button
											type="button"
											onclick={() => applyChamberPreset(cp)}
											class="cursor-pointer rounded-xl border p-2.5 text-left transition-[border-color,background-color] duration-150 {isChamberMatch
												? 'border-accent-border bg-accent-soft'
												: 'border-border bg-surface hover:border-ink-muted'}"
										>
											<div class="text-sm font-semibold text-ink">
												{isEn ? cp.titleEn : cp.titleId}
											</div>
											<div class="mt-0.5 text-sm text-ink-muted">
												{isEn ? cp.noteEn : cp.noteId}
											</div>
										</button>
									{/each}
								</div>
							</div>

							<div class="grid gap-4 sm:grid-cols-2">
								<div>
									<label for="silencer-shape" class="block text-sm font-medium text-ink">
										{isEn ? 'Silencer shape' : 'Bentuk tabung silincer'}
									</label>
									<select
										id="silencer-shape"
										bind:value={silencerShape}
										class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
									>
										<option value="round">{isEn ? 'Round cylinder' : 'Bulat standar'}</option>
										<option value="oval">{isEn ? 'Oval (+Rp65.000)' : 'Oval padat (+Rp65.000)'}</option>
										<option value="hexagonal">
											{isEn ? 'Hexagonal (+Rp95.000)' : 'Hexagonal (+Rp95.000)'}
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
										<option value={22}>22 cm ({isEn ? 'Shorty crisp' : 'Pendek garing'})</option>
										<option value={28}>28 cm ({isEn ? 'Mid punch' : 'Sedang padat'})</option>
										<option value={35}>35 cm ({isEn ? 'Long deep +Rp45k' : 'Panjang adem +Rp45rb'})</option>
									</select>
								</div>
							</div>

							<div>
								<span class="block text-sm font-medium text-ink">
									{isEn ? 'Internal perforated core (Sarangan)' : 'Saringan dalam (Sarangan)'}
								</span>
								<div
									role="group"
									aria-label={isEn ? 'Baffle core type' : 'Tipe sarangan'}
									class="mt-1.5 grid grid-cols-3 rounded-xl border border-border bg-surface-alt p-1"
								>
									{#each [
										{ id: 'sarangan_full', idLabel: 'Full adem', enLabel: 'Full core' },
										{ id: 'sarteng', idLabel: 'Sarteng (+20rb)', enLabel: 'Half (+20k)' },
										{ id: 'bor_boran', idLabel: 'Bor-boran (+30rb)', enLabel: 'Drilled (+30k)' }
									] as baf}
										<button
											type="button"
											aria-pressed={baffleType === baf.id}
											onclick={() => {
												baffleType = baf.id as BaffleType;
												if (baffleType === 'bor_boran') exhaustUsage = 'track_competition';
											}}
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

							<div class="grid gap-4 sm:grid-cols-2">
								<div>
									<label for="endcap-type" class="block text-sm font-medium text-ink">
										{isEn ? 'End-cap / outlet tip' : 'Moncong belakang'}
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
											{isEn ? 'Domed Jenong (+Rp55.000)' : 'Moncong Jenong (+Rp55.000)'}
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
									<label for="bracket-type" class="block text-sm font-medium text-ink">
										{isEn ? 'Mounting bracket' : 'Dudukan bracket'}
									</label>
									<select
										id="bracket-type"
										bind:value={bracketType}
										class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
									>
										<option value="matic_arm">
											{isEn ? 'Matic arm (Beat / Vario)' : 'Lengan matic (Beat / Vario)'}
										</option>
										<option value="welded_tab">
											{isEn ? 'Welded ear (NMAX / Aerox)' : 'Kupingan las (NMAX / Aerox)'}
										</option>
										<option value="strap_clamp">
											{isEn ? 'Strap clamp (+Rp35.000)' : 'Klem sabuk (+Rp35.000)'}
										</option>
									</select>
								</div>
							</div>

							<div class="flex items-center justify-between rounded-xl bg-surface-alt px-4 py-3">
								<div>
									<label for="db-killer-parts" class="block text-sm font-medium text-ink">
										{isEn ? 'Include removable dB killer' : 'Sertakan dB killer lepas-pasang'}
									</label>
									<span class="text-sm text-ink-muted">
										{isEn ? 'Visible inside outlet camera.' : 'Tampak pada kamera Moncong & dB.'}
									</span>
								</div>
								<input
									id="db-killer-parts"
									type="checkbox"
									bind:checked={dbKiller}
									class="h-5 w-5 cursor-pointer accent-accent"
								/>
							</div>
						</div>
					{/if}

					<!-- HEAT SHIELD / TAMENG MODULE (Full Assembly, Silencer Only, OR Heat Shield Only) -->
					{#if exhaustScope !== 'header_only'}
						<div class="space-y-4 border-t border-border pt-4">
							<div>
								<label for="heat-shield" class="block text-sm font-medium text-ink">
									{exhaustScope === 'heat_shield_only'
										? isEn
											? 'Heat shield model (includes stand-off bolts)'
											: 'Model tameng knalpot (termasuk baut spacer stainless)'
										: isEn
											? 'Side heat shield / cover'
											: 'Tameng pelindung samping'}
								</label>
								<select
									id="heat-shield"
									bind:value={heatShield}
									class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
								>
									<option value="silver_metallic">
										{exhaustScope === 'heat_shield_only'
											? isEn
												? 'Laser-cut brushed stainless (Rp125.000)'
												: 'Plat laser-cut stainless silver (Rp125.000)'
											: isEn
												? 'Laser-cut silver shield (+Rp55.000)'
												: 'Tameng laser-cut silver (+Rp55.000)'}
									</option>
									<option value="black_matte">
										{exhaustScope === 'heat_shield_only'
											? isEn
												? 'Laser-cut matte black coat (Rp125.000)'
												: 'Plat laser-cut hitam doff (Rp125.000)'
											: isEn
												? 'Laser-cut matte black (+Rp55.000)'
												: 'Tameng laser-cut hitam (+Rp55.000)'}
									</option>
									<option value="carbon_look">
										{exhaustScope === 'heat_shield_only'
											? isEn
												? 'Carbon weave heat shield (Rp165.000)'
												: 'Tameng motif carbon (Rp165.000)'
											: isEn
												? 'Carbon look shield (+Rp95.000)'
												: 'Tameng motif carbon (+Rp95.000)'}
									</option>
									<option value="oem_cover">
										{exhaustScope === 'heat_shield_only'
											? isEn
												? 'OEM ribbed matte cover (Rp85.000)'
												: 'Cover model OEM hitam (Rp85.000)'
											: isEn
												? 'OEM matte black cover (+Rp25.000)'
												: 'Cover OEM hitam (+Rp25.000)'}
									</option>
									{#if exhaustScope !== 'heat_shield_only'}
										<option value="none">
											{isEn ? 'No heat shield (clean barrel)' : 'Tanpa tameng (tabung polos)'}
										</option>
									{/if}
								</select>
							</div>

							{#if engravingApplicable}
								<div>
									<label for="part-engraving" class="block text-sm font-medium text-ink">
										{isEn
											? 'Laser engraving text (+Rp50.000, optional)'
											: 'Teks grafir laser (+Rp50.000, opsional)'}
									</label>
									<input
										id="part-engraving"
										bind:value={engravingText}
										maxlength="26"
										onfocus={() => {
											cameraPreset = 'engraving';
											stageRef?.focusPreset('engraving');
										}}
										placeholder={isEn ? 'Leave blank for no engraving' : 'Kosongkan bila tanpa grafir'}
										class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
									/>
								</div>
							{/if}
						</div>
					{/if}

					<!-- SURFACE FINISH SWATCHES (When applicable to header or silencer) -->
					{#if exhaustScope !== 'heat_shield_only'}
						<div class="space-y-4 border-t border-border pt-4">
							<div class="flex items-center justify-between gap-2">
								<span class="text-sm font-semibold text-ink">
									{isEn ? 'Surface finish' : 'Warna & finishing logam'}
								</span>
								{#if exhaustScope === 'full_assembly' || exhaustScope === 'silencer_only'}
									<label class="inline-flex cursor-pointer items-center gap-2 text-sm text-ink-muted">
										<input
											type="checkbox"
											bind:checked={unifiedFinish}
											class="h-4 w-4 accent-accent"
										/>
										<span>{isEn ? 'Match parts' : 'Seragamkan warna'}</span>
									</label>
								{/if}
							</div>

							{#if exhaustScope === 'header_only'}
								<div class="grid grid-cols-2 gap-2">
									{#each finishOptions.filter((o) => o.allowOnHeader) as opt}
										<button
											type="button"
											onclick={() => (headerFinish = opt.id)}
											class="flex cursor-pointer items-center gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-[border-color,background-color] duration-150 {headerFinish ===
											opt.id
												? 'border-accent-border bg-accent-soft text-ink'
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
							{:else if unifiedFinish}
								<div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
									{#each finishOptions as opt}
										<button
											type="button"
											onclick={() => (globalFinish = opt.id)}
											class="flex cursor-pointer items-center gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-[border-color,background-color] duration-150 {globalFinish ===
											opt.id
												? 'border-accent-border bg-accent-soft text-ink'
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
								{#if globalFinish === 'carbon_look' && exhaustScope === 'full_assembly'}
									<p class="text-sm text-warn">
										{isEn
											? 'Carbon applies to silencer & tip; header remains metallic for heat safety.'
											: 'Carbon diterapkan di silincer & moncong; leher tetap metalik agar tahan suhu mesin.'}
									</p>
								{/if}
							{:else}
								{#if exhaustScope === 'full_assembly'}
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
														? 'border-accent-border bg-accent-soft text-ink'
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
													? 'border-accent-border bg-accent-soft text-ink'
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
											{isEn ? 'End-cap color' : 'Warna moncong belakang'}
										</span>
										<div class="mt-1.5 grid grid-cols-2 gap-2">
											{#each finishOptions as opt}
												<button
													type="button"
													onclick={() => (endCapFinish = opt.id)}
													class="flex cursor-pointer items-center gap-2 rounded-xl border px-2.5 py-2 text-left text-sm transition-[border-color,background-color] duration-150 {endCapFinish ===
													opt.id
														? 'border-accent-border bg-accent-soft text-ink'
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
					{/if}
				</div>

			<!-- TAB 3: BIKE FITMENT, POLOS/BRANDED PACKAGING & NOTES -->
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
								{isEn ? 'Model / series' : 'Tipe motor'}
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
								{isEn ? 'Engine (cc)' : 'Mesin (cc)'}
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
								{exhaustScope === 'header_only'
									? isEn
										? 'Outlet (mm)'
										: 'Outlet (mm)'
									: isEn
										? 'Inlet (mm)'
										: 'Inlet (mm)'}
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

					{#if canSimulateSound}
						<div>
							<label for="exhaust-usage" class="block text-sm font-medium text-ink">
								{isEn ? 'Usage classification' : 'Peruntukan pemakaian'}
							</label>
							<select
								id="exhaust-usage"
								bind:value={exhaustUsage}
								class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
							>
								<option value="daily_street">
									{isEn ? 'Daily street (noise compliant)' : 'Harian jalan raya (ramah kebisingan)'}
								</option>
								<option value="track_competition">
									{isEn ? 'Track / closed circuit' : 'Balap / sirkuit tertutup'}
								</option>
							</select>
							{#if exhaustUsage === 'track_competition'}
								<p class="mt-1.5 text-sm text-warn">
									{isEn
										? 'Compliance notice: competition variants are built for closed circuits only.'
										: 'Catatan kepatuhan: spek kompetisi hanya disarankan untuk sirkuit tertutup.'}
								</p>
							{/if}
						</div>
					{/if}

					<div>
						<label for="exhaust-packaging" class="block text-sm font-medium text-ink">
							{isEn ? 'Packaging instruction (QC verified)' : 'Standar kemasan pengiriman (diverifikasi QC)'}
						</label>
						<select
							id="exhaust-packaging"
							bind:value={packagingType}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2.5 text-base text-ink"
						>
							<option value="plain">
								{isEn ? 'Plain unbranded box (Rp0)' : 'Polos tanpa merek (Rp0)'}
							</option>
							<option value="maker_branded">
								{isEn ? 'maker.id standard branding (Rp0)' : 'Branding standar maker.id (Rp0)'}
							</option>
							<option value="custom_branded">
								{isEn
									? 'Custom client branding (+Rp20.000/unit)'
									: 'Custom branding logo klien (+Rp20.000/unit)'}
							</option>
						</select>
					</div>

					{#if !mandatoryWoodCrating}
						<label class="flex cursor-pointer items-center justify-between rounded-xl bg-surface-alt px-4 py-3">
							<div>
								<span class="block text-sm font-medium text-ink">
									{isEn ? 'Add optional wood crating (+Rp35.000)' : 'Tambah packing kayu ekstra (+Rp35.000)'}
								</span>
								<span class="text-sm text-ink-muted">
									{isEn
										? 'Optional for standalone heat shield plate.'
										: 'Opsional untuk pengiriman tameng plat ringan.'}
								</span>
							</div>
							<input
								type="checkbox"
								bind:checked={optionalWoodCrating}
								class="h-5 w-5 accent-accent"
							/>
						</label>
					{/if}

					<div>
						<label for="exhaust-notes" class="block text-sm font-medium text-ink">
							{isEn ? 'Workshop technical notes (optional)' : 'Catatan khusus bengkel (opsional)'}
						</label>
						<textarea
							id="exhaust-notes"
							rows="2"
							bind:value={notes}
							placeholder={isEn
								? 'Example: Bore-up 180cc, include O2 sensor bung'
								: 'Contoh: Mesin bore-up 180cc, minta lubang sensor O2 atau jarak baut tameng 19 cm'}
							class="mt-1.5 w-full rounded-xl border border-border bg-surface px-3 py-2 text-base text-ink"
						></textarea>
					</div>
				</div>
			{/if}

			<!-- Jet-Black Obsidian Price breakdown & Electric Lime Primary CTA -->
			<div class="space-y-3 rounded-2xl border border-obsidian-border bg-obsidian p-4 text-obsidian-ink">
				<div class="space-y-1 text-sm tabular-nums">
					<div class="flex justify-between text-obsidian-muted">
						<span>{scopeLabel(exhaustScope)}</span>
						<span class="text-obsidian-ink">{formatIdr(unitPriceIdr)} x {safeQty}</span>
					</div>
					{#if discountPct > 0}
						<div class="flex justify-between text-accent">
							<span>
								{isEn
									? `Quantity tier discount (${discountPct}%)`
									: `Diskon kuantitas (${discountPct}%)`}
							</span>
							<span>-{formatIdr(unitPriceIdr * safeQty - subtotalIdr)}</span>
						</div>
					{/if}
					<div class="flex justify-between text-obsidian-muted">
						<span>{packagingLabel(packagingType)}</span>
						<span class="text-obsidian-ink">{formatIdr(packagingFeeIdr)}</span>
					</div>
					{#if useWoodCrating}
						<div class="flex justify-between text-obsidian-muted">
							<span>
								{mandatoryWoodCrating
									? isEn
										? 'Mandatory wood crating & cargo guard'
										: 'Packing kayu wajib & proteksi kargo'
									: isEn
										? 'Optional wood crating'
										: 'Packing kayu tambahan'}
							</span>
							<span class="text-obsidian-ink">{formatIdr(woodCratingFeeIdr)}</span>
						</div>
					{/if}
				</div>

				<div class="flex items-center justify-between gap-4 border-t border-obsidian-border pt-3">
					<div>
						<div class="text-sm text-obsidian-muted">{isEn ? 'Estimated total' : 'Estimasi total'}</div>
						<div class="font-display text-lg font-bold text-accent tabular-nums">
							{formatIdr(estimatedTotalIdr)}
						</div>
					</div>
					<button
						type="submit"
						class="inline-flex cursor-pointer items-center gap-2 rounded-full bg-accent px-5 py-2.5 text-sm font-semibold text-accent-ink transition-[background-color,transform] duration-150 hover:bg-accent-hover active:scale-[0.98]"
					>
						<span>{isEn ? 'Review brief & order' : 'Tinjau brief & pesan'}</span>
						<span aria-hidden="true">&rarr;</span>
					</button>
				</div>
			</div>
		</form>
	</div>
</div>

<dialog
	bind:this={summaryDialog}
	class="m-auto w-full max-w-xl rounded-2xl border border-border bg-surface p-6 text-ink backdrop:bg-black/60"
>
	<div class="space-y-4">
		<div class="flex items-start justify-between gap-4">
			<div>
				<h2 class="font-display text-lg font-bold text-ink">
					{isEn ? 'Production Brief & Digital Proofing' : 'Ringkasan Pesanan & Digital Proofing'}
				</h2>
				<p class="mt-0.5 text-sm text-ink-muted">
					{isEn
						? 'Verified workshop sends dimension sketch & laser layout for your approval before welding.'
						: 'Mitra bengkel mengirim sketsa ukuran & posisi grafir untuk kamu setujui sebelum las dimulai.'}
				</p>
			</div>
			<button
				type="button"
				onclick={() => summaryDialog?.close()}
				class="cursor-pointer rounded-lg border border-border px-2.5 py-1 text-sm text-ink-muted transition-[color,border-color] duration-150 hover:border-ink-muted hover:text-ink"
			>
				{isEn ? 'Close' : 'Tutup'}
			</button>
		</div>

		{#if capturedSnapshot}
			<img
				src={capturedSnapshot}
				alt={isEn ? '3D exhaust configuration snapshot' : 'Pratinjau 3D konfigurasi knalpot'}
				class="max-h-56 w-full rounded-xl border border-border bg-surface-alt object-contain"
			/>
		{/if}

		<div class="grid grid-cols-2 gap-3 border-y border-border py-3 text-sm">
			<div>
				<div class="text-ink-muted">{isEn ? 'Order scope' : 'Cakupan pesanan'}</div>
				<div class="font-semibold text-ink">{scopeLabel(exhaustScope)}</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Vehicle fitment' : 'Spesifikasi motor'}</div>
				<div class="font-medium text-ink tabular-nums">
					{briefPayload.vehicle_brand} {briefPayload.vehicle_model} ({briefPayload.vehicle_year} · {briefPayload.engine_cc} cc · {briefPayload.inlet_mm} mm)
				</div>
			</div>
			<div>
				<div class="text-ink-muted">
					{canSimulateSound
						? isEn
							? 'Sound & parts'
							: 'Arah suara & part'
						: isEn
							? 'Component finish'
							: 'Detail komponen'}
				</div>
				<div class="font-medium text-ink">
					{#if exhaustScope === 'header_only'}
						{parts.header_type === 'pie_cut_tig' ? 'Pie-Cut TIG' : 'Bending PNP'} · {finishLabel(parts.header_finish)}
					{:else if exhaustScope === 'heat_shield_only'}
						{parts.heat_shield} {hasEngraving ? `· Grafir "${engravingText.trim()}"` : ''}
					{:else}
						{parts.silencer_shape} {parts.silencer_length_cm} cm · {parts.baffle_type} · {parts.end_cap_type}
					{/if}
				</div>
			</div>
			<div>
				<div class="text-ink-muted">{isEn ? 'Packaging & QC' : 'Kemasan & QC'}</div>
				<div class="font-medium text-ink">{packagingLabel(packagingType)}</div>
			</div>
		</div>

		<div class="flex flex-wrap items-baseline justify-between gap-2 rounded-xl bg-surface-alt px-4 py-3 text-sm tabular-nums">
			<div>
				<span class="text-ink-muted">{isEn ? 'Total estimate' : 'Estimasi total'} ({safeQty} unit): </span>
				<span class="text-lg font-bold text-ink">
					{formatIdr(serverEstimate ? serverEstimate.total_idr : estimatedTotalIdr)}
				</span>
			</div>
			<div>
				{#if estimateStatus === 'loading'}
					<span class="text-ink-muted">
						{isEn ? 'Verifying with server...' : 'Memverifikasi harga server...'}
					</span>
				{:else if estimateStatus === 'verified' && serverEstimate}
					<span class="font-medium text-ok">
						{isEn
							? `Verified · SLA ${serverEstimate.estimated_sla_days} days`
							: `Terverifikasi server · SLA ${serverEstimate.estimated_sla_days} hari`}
					</span>
				{:else}
					<span class="text-ink-muted">
						{estimateError
							? `${isEn ? 'Local estimate' : 'Estimasi lokal'} (${estimateError})`
							: isEn
								? 'Local calculation active'
								: 'Kalkulasi lokal aktif'}
					</span>
				{/if}
			</div>
		</div>

		{#if submittedTicketRef}
			<div class="space-y-2 rounded-xl bg-accent-soft p-4 text-sm">
				<div class="font-semibold text-ink tabular-nums">
					{isEn
						? `Proofing draft registered: ${submittedTicketRef}`
						: `Draf tiket proofing tercatat: ${submittedTicketRef}`}
				</div>
				<p class="text-ink-muted">
					{isEn
						? 'Your configuration is locked in local draft. Copy the brief below or continue when escrow checkout opens.'
						: 'Spesifikasi rakitanmu sudah terkunci. Salin ringkasan brief di bawah untuk konfirmasi sketsa ukuran bersama admin dan bengkel mitra.'}
				</p>
			</div>
		{:else}
			<div class="grid gap-3 sm:grid-cols-2">
				<div>
					<label for="buyer-name" class="block text-sm font-medium text-ink">
						{isEn ? 'Your name' : 'Nama pemesan'}
					</label>
					<input
						id="buyer-name"
						bind:value={buyerName}
						placeholder={isEn ? 'Full name' : 'Nama lengkap'}
						class="mt-1 w-full rounded-xl border border-border bg-surface px-3 py-2 text-base text-ink"
					/>
				</div>
				<div>
					<label for="buyer-wa" class="block text-sm font-medium text-ink">
						{isEn ? 'WhatsApp number (for proofing)' : 'Nomor WhatsApp (kiriman proofing)'}
					</label>
					<input
						id="buyer-wa"
						type="tel"
						bind:value={buyerWhatsapp}
						placeholder="0812xxxxxxxx"
						class="mt-1 w-full rounded-xl border border-border bg-surface px-3 py-2 text-base text-ink tabular-nums"
					/>
				</div>
			</div>
		{/if}

		<div class="flex flex-wrap items-center justify-end gap-3 pt-1">
			<button
				type="button"
				onclick={copyOrderSummary}
				class="cursor-pointer rounded-xl border border-border bg-surface px-4 py-2.5 text-sm font-medium text-ink transition-[border-color] duration-150 hover:border-ink-muted"
			>
				{copiedBrief
					? isEn
						? 'Brief copied'
						: 'Ringkasan tersalin'
					: isEn
						? 'Copy order summary'
						: 'Salin ringkasan pesanan'}
			</button>

			{#if !submittedTicketRef}
				<button
					type="button"
					onclick={submitProofingRequest}
					class="cursor-pointer rounded-xl bg-accent px-5 py-2.5 text-sm font-semibold text-accent-ink transition-[background-color] duration-150 hover:bg-accent-hover"
				>
					{isEn ? 'Lock brief for digital proofing' : 'Kunci brief & ajukan proofing'}
				</button>
			{/if}
		</div>

		<details class="rounded-xl bg-surface-alt p-3 text-sm">
			<summary class="cursor-pointer font-medium text-ink">
				{isEn ? 'Technical JSON payload (custom_brief)' : 'Payload teknis JSON (custom_brief)'}
			</summary>
			<pre class="mt-2 max-h-40 overflow-auto font-sans text-sm text-ink-muted tabular-nums">{JSON.stringify(briefPayload, null, 2)}</pre>
		</details>
	</div>
</dialog>
