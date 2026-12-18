export type ProductCategory = 'exhaust' | 'engraving';

export type PackagingType = 'plain' | 'maker_branded' | 'custom_branded';

export type ExhaustScope = 'full_assembly' | 'silencer_only' | 'header_only' | 'heat_shield_only';

export type ExhaustTier = 'standar_racing' | 'full_system_racing';

export type ExhaustFinish =
	| 'silver_metallic'
	| 'black_matte'
	| 'black_gloss'
	| 'titanium_burn'
	| 'carbon_look';

export type HeaderType = 'slip_on' | 'bending_standard' | 'pie_cut_tig';

export type SilencerShape = 'round' | 'oval' | 'hexagonal';

export type EndCapType =
	| 'conical'
	| 'slash_cut'
	| 'copy_cms'
	| 'moncong_jenong'
	| 'flat_cnc'
	| 'carbon_tip';

export type BaffleType = 'sarangan_full' | 'sarteng' | 'bor_boran';

export type HeatShieldType = 'none' | 'oem_cover' | 'black_matte' | 'silver_metallic' | 'carbon_look';

export type BracketType = 'welded_tab' | 'matic_arm' | 'strap_clamp';

export type SoundProfile = 'bass_adem' | 'bass_padat' | 'garing_racing';

export interface ExhaustParts {
	scope?: ExhaustScope;
	tier: ExhaustTier;
	header_type: HeaderType;
	header_finish: ExhaustFinish;
	silencer_shape: SilencerShape;
	silencer_length_cm: number;
	silencer_finish: ExhaustFinish;
	end_cap_type: EndCapType;
	end_cap_finish: ExhaustFinish;
	baffle_type: BaffleType;
	heat_shield: HeatShieldType;
	bracket_type: BracketType;
}

export type StoneShape = 'river_oval' | 'andesite_rect' | 'marble_round';

export type StoneMaterial = 'batu_kali' | 'batu_andesit' | 'marmer_putih' | 'marmer_hitam';

export type EngravingFill = 'natural_frost' | 'gold_paint' | 'white_paint';

export interface ProductTemplate {
	id: string;
	category: ProductCategory;
	name: string;
	slug: string;
	retail_price_idr: number;
	custom_branding_fee_idr: number;
	wood_crating_fee_idr: number;
	requires_wood_crating: boolean;
	requires_proofing: boolean;
	sla_days: number;
}

export interface PriceEstimateRequest {
	template_id: string;
	qty: number;
	packaging_type: PackagingType;
	requires_wood_crating: boolean;
	exhaust_parts?: ExhaustParts;
	has_engraving?: boolean;
	stone_shape?: StoneShape;
	engraving_fill?: EngravingFill;
}

export interface PriceEstimateResponse {
	template_id: string;
	unit_price_idr: number;
	subtotal_idr: number;
	packaging_fee_idr: number;
	wood_crating_idr: number;
	total_idr: number;
	estimated_sla_days: number;
}

export interface HealthResponse {
	status: string;
	service: string;
	db_connected: boolean;
}

export interface ApiErrorEnvelope {
	error?: {
		code?: string;
		message?: string;
	};
}

export interface ExhaustBrief {
	vehicle_brand: string;
	vehicle_model: string;
	vehicle_year: number;
	engine_cc: number;
	system_type: string;
	material: string;
	inlet_mm: number;
	sound_profile: SoundProfile;
	db_killer: boolean;
	exhaust_usage: string;
	parts?: ExhaustParts;
	engraving_text?: string;
	notes?: string;
}

export interface PlacementMm {
	x_mm: number;
	y_mm: number;
	width_mm: number;
	height_mm: number;
	rotation_deg: number;
}

export interface EngravingBrief {
	material_variant: StoneMaterial;
	engraving_method: string;
	stone_shape?: StoneShape;
	engraving_fill?: EngravingFill;
	placement: PlacementMm;
	engraving_text?: string;
	notes?: string;
}

export function exhaustTierBasePriceIdr(tier: ExhaustTier): number {
	return tier === 'standar_racing' ? 290_000 : 850_000;
}

export function exhaustRequiresWoodCrating(parts: ExhaustParts): boolean {
	return (parts.scope ?? 'full_assembly') !== 'heat_shield_only';
}

function calcSilencerAddonsIdr(parts: ExhaustParts, hasEngraving: boolean): number {
	const silencerShapeDelta: Record<SilencerShape, number> = {
		round: 0,
		oval: 65_000,
		hexagonal: 95_000
	};
	const silencerFinishDelta: Record<ExhaustFinish, number> = {
		silver_metallic: 0,
		black_matte: parts.tier === 'standar_racing' ? 0 : 75_000,
		black_gloss: 90_000,
		titanium_burn: 150_000,
		carbon_look: 180_000
	};
	const endCapDelta: Record<EndCapType, number> = {
		conical: 0,
		slash_cut: 35_000,
		copy_cms: 45_000,
		moncong_jenong: 55_000,
		flat_cnc: 60_000,
		carbon_tip: 140_000
	};
	const endCapFinishDelta: Record<ExhaustFinish, number> = {
		silver_metallic: 0,
		black_matte: 25_000,
		black_gloss: 30_000,
		titanium_burn: 45_000,
		carbon_look: 65_000
	};
	const baffleDelta: Record<BaffleType, number> = {
		sarangan_full: 0,
		sarteng: 20_000,
		bor_boran: 30_000
	};
	const heatShieldDelta: Record<HeatShieldType, number> = {
		none: 0,
		oem_cover: 25_000,
		black_matte: 55_000,
		silver_metallic: 55_000,
		carbon_look: 95_000
	};
	const bracketDelta: Record<BracketType, number> = {
		welded_tab: 0,
		matic_arm: 0,
		strap_clamp: 35_000
	};

	const lengthDelta = parts.silencer_length_cm >= 34 ? 45_000 : 0;
	const capFinish =
		parts.end_cap_type === 'carbon_tip' ? 0 : endCapFinishDelta[parts.end_cap_finish];

	return (
		silencerShapeDelta[parts.silencer_shape] +
		lengthDelta +
		silencerFinishDelta[parts.silencer_finish] +
		endCapDelta[parts.end_cap_type] +
		capFinish +
		baffleDelta[parts.baffle_type] +
		heatShieldDelta[parts.heat_shield] +
		bracketDelta[parts.bracket_type] +
		(hasEngraving ? 50_000 : 0)
	);
}

export function calcExhaustAddonIdr(parts: ExhaustParts, hasEngraving: boolean): number {
	const headerDelta =
		parts.tier === 'standar_racing'
			? parts.header_type === 'pie_cut_tig'
				? 240_000
				: 0
			: parts.header_type === 'pie_cut_tig'
				? 380_000
				: parts.header_type === 'bending_standard'
					? 220_000
					: 0;
	const headerFinishDelta: Record<ExhaustFinish, number> = {
		silver_metallic: 0,
		black_matte: 50_000,
		black_gloss: 60_000,
		titanium_burn: 120_000,
		carbon_look: 0
	};
	const hFinish = parts.header_type === 'slip_on' ? 0 : headerFinishDelta[parts.header_finish];
	return headerDelta + hFinish + calcSilencerAddonsIdr(parts, hasEngraving);
}

export function calcExhaustUnitPriceIdr(parts: ExhaustParts, hasEngraving: boolean): number {
	const scope = parts.scope ?? 'full_assembly';
	const headerFinishDelta: Record<ExhaustFinish, number> = {
		silver_metallic: 0,
		black_matte: 50_000,
		black_gloss: 60_000,
		titanium_burn: 120_000,
		carbon_look: 0
	};

	if (scope === 'full_assembly') {
		return exhaustTierBasePriceIdr(parts.tier) + calcExhaustAddonIdr(parts, hasEngraving);
	}
	if (scope === 'silencer_only') {
		const baseSilencer = parts.tier === 'standar_racing' ? 210_000 : 520_000;
		return baseSilencer + calcSilencerAddonsIdr(parts, hasEngraving);
	}
	if (scope === 'header_only') {
		const effectiveHeader = parts.header_type === 'slip_on' ? 'bending_standard' : parts.header_type;
		const baseHeader =
			parts.tier === 'standar_racing'
				? effectiveHeader === 'pie_cut_tig'
					? 340_000
					: 165_000
				: effectiveHeader === 'pie_cut_tig'
					? 460_000
					: 240_000;
		return baseHeader + headerFinishDelta[parts.header_finish];
	}
	const effectiveShield = parts.heat_shield === 'none' ? 'silver_metallic' : parts.heat_shield;
	const baseShield =
		effectiveShield === 'oem_cover'
			? 85_000
			: effectiveShield === 'carbon_look'
				? 165_000
				: 125_000;
	return baseShield + (hasEngraving ? 50_000 : 0);
}

export function calcStoneAddonIdr(shape: StoneShape, fill: EngravingFill): number {
	const shapeDelta: Record<StoneShape, number> = {
		andesite_rect: 0,
		river_oval: 20_000,
		marble_round: 35_000
	};
	const fillDelta: Record<EngravingFill, number> = {
		natural_frost: 0,
		white_paint: 15_000,
		gold_paint: 25_000
	};
	return shapeDelta[shape] + fillDelta[fill];
}

export function tierDiscountPct(qty: number): number {
	if (qty >= 20) return 15;
	if (qty >= 5) return 8;
	return 0;
}

export function formatIdr(amountIdr: number): string {
	return new Intl.NumberFormat('id-ID', {
		style: 'currency',
		currency: 'IDR',
		maximumFractionDigits: 0
	}).format(amountIdr);
}
