use crate::DomainError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExhaustScope {
    #[default]
    FullAssembly,
    SilencerOnly,
    HeaderOnly,
    HeatShieldOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExhaustTier {
    #[default]
    StandarRacing,
    FullSystemRacing,
}

impl ExhaustTier {
    pub fn base_price_idr(self) -> i64 {
        match self {
            Self::StandarRacing => 290_000,
            Self::FullSystemRacing => 850_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExhaustFinish {
    #[default]
    SilverMetallic,
    BlackMatte,
    BlackGloss,
    TitaniumBurn,
    CarbonLook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HeaderType {
    SlipOn,
    #[default]
    BendingStandard,
    PieCutTig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SilencerShape {
    #[default]
    Round,
    Oval,
    Hexagonal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EndCapType {
    #[default]
    Conical,
    SlashCut,
    CopyCms,
    MoncongJenong,
    FlatCnc,
    CarbonTip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BaffleType {
    #[default]
    SaranganFull,
    Sarteng,
    BorBoran,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HeatShieldType {
    #[default]
    None,
    OemCover,
    BlackMatte,
    SilverMetallic,
    CarbonLook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BracketType {
    #[default]
    WeldedTab,
    MaticArm,
    StrapClamp,
}

/// Konfigurasi modular bagian knalpot (cakupan utuh/part, tier, leher angsa, tabung silincer, tutup, sarangan, tameng, bracket, dan finishing).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExhaustParts {
    #[serde(default)]
    pub scope: ExhaustScope,
    #[serde(default)]
    pub tier: ExhaustTier,
    #[serde(default)]
    pub header_type: HeaderType,
    #[serde(default)]
    pub header_finish: ExhaustFinish,
    #[serde(default)]
    pub silencer_shape: SilencerShape,
    #[serde(default = "default_silencer_length_cm")]
    pub silencer_length_cm: u16,
    #[serde(default)]
    pub silencer_finish: ExhaustFinish,
    #[serde(default)]
    pub end_cap_type: EndCapType,
    #[serde(default)]
    pub end_cap_finish: ExhaustFinish,
    #[serde(default)]
    pub baffle_type: BaffleType,
    #[serde(default)]
    pub heat_shield: HeatShieldType,
    #[serde(default)]
    pub bracket_type: BracketType,
}

fn default_silencer_length_cm() -> u16 {
    28
}

impl ExhaustParts {
    pub fn requires_mandatory_wood_crating(&self) -> bool {
        self.scope != ExhaustScope::HeatShieldOnly
    }

    pub fn validate(&self) -> Result<(), DomainError> {
        match self.scope {
            ExhaustScope::FullAssembly => {
                if !(18..=45).contains(&self.silencer_length_cm) {
                    return Err(DomainError::Validation(
                        "panjang tabung silincer harus antara 18-45 cm".to_string(),
                    ));
                }
                if self.header_type != HeaderType::SlipOn
                    && self.header_finish == ExhaustFinish::CarbonLook
                {
                    return Err(DomainError::Validation(
                        "finishing carbon tidak tersedia untuk leher angsa karena suhu tinggi"
                            .to_string(),
                    ));
                }
            }
            ExhaustScope::SilencerOnly => {
                if !(18..=45).contains(&self.silencer_length_cm) {
                    return Err(DomainError::Validation(
                        "panjang tabung silincer harus antara 18-45 cm".to_string(),
                    ));
                }
            }
            ExhaustScope::HeaderOnly => {
                if self.header_type == HeaderType::SlipOn {
                    return Err(DomainError::Validation(
                        "pesanan leher angsa wajib memilih tipe bending atau pie-cut TIG"
                            .to_string(),
                    ));
                }
                if self.header_finish == ExhaustFinish::CarbonLook {
                    return Err(DomainError::Validation(
                        "finishing carbon tidak tersedia untuk leher angsa karena suhu tinggi"
                            .to_string(),
                    ));
                }
            }
            ExhaustScope::HeatShieldOnly => {
                if self.heat_shield == HeatShieldType::None {
                    return Err(DomainError::Validation(
                        "pesanan tameng knalpot wajib memilih model tameng atau cover".to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    fn header_finish_delta(&self) -> i64 {
        match self.header_finish {
            ExhaustFinish::SilverMetallic | ExhaustFinish::CarbonLook => 0,
            ExhaustFinish::BlackMatte => 50_000,
            ExhaustFinish::BlackGloss => 60_000,
            ExhaustFinish::TitaniumBurn => 120_000,
        }
    }

    fn silencer_addons_idr(&self, has_engraving: bool) -> Result<i64, DomainError> {
        let silencer_shape_delta: i64 = match self.silencer_shape {
            SilencerShape::Round => 0,
            SilencerShape::Oval => 65_000,
            SilencerShape::Hexagonal => 95_000,
        };
        let silencer_length_delta: i64 = if self.silencer_length_cm >= 34 {
            45_000
        } else {
            0
        };
        let silencer_finish_delta: i64 = match (self.tier, self.silencer_finish) {
            (ExhaustTier::StandarRacing, ExhaustFinish::BlackMatte) => 0,
            (_, ExhaustFinish::SilverMetallic) => 0,
            (_, ExhaustFinish::BlackMatte) => 75_000,
            (_, ExhaustFinish::BlackGloss) => 90_000,
            (_, ExhaustFinish::TitaniumBurn) => 150_000,
            (_, ExhaustFinish::CarbonLook) => 180_000,
        };
        let end_cap_delta: i64 = match self.end_cap_type {
            EndCapType::Conical => 0,
            EndCapType::SlashCut => 35_000,
            EndCapType::CopyCms => 45_000,
            EndCapType::MoncongJenong => 55_000,
            EndCapType::FlatCnc => 60_000,
            EndCapType::CarbonTip => 140_000,
        };
        let end_cap_finish_delta: i64 = if self.end_cap_type == EndCapType::CarbonTip {
            0
        } else {
            match self.end_cap_finish {
                ExhaustFinish::SilverMetallic => 0,
                ExhaustFinish::BlackMatte => 25_000,
                ExhaustFinish::BlackGloss => 30_000,
                ExhaustFinish::TitaniumBurn => 45_000,
                ExhaustFinish::CarbonLook => 65_000,
            }
        };
        let baffle_delta: i64 = match self.baffle_type {
            BaffleType::SaranganFull => 0,
            BaffleType::Sarteng => 20_000,
            BaffleType::BorBoran => 30_000,
        };
        let heat_shield_delta: i64 = match self.heat_shield {
            HeatShieldType::None => 0,
            HeatShieldType::OemCover => 25_000,
            HeatShieldType::BlackMatte | HeatShieldType::SilverMetallic => 55_000,
            HeatShieldType::CarbonLook => 95_000,
        };
        let bracket_delta: i64 = match self.bracket_type {
            BracketType::WeldedTab | BracketType::MaticArm => 0,
            BracketType::StrapClamp => 35_000,
        };
        let engraving_delta: i64 = if has_engraving { 50_000 } else { 0 };

        [
            silencer_shape_delta,
            silencer_length_delta,
            silencer_finish_delta,
            end_cap_delta,
            end_cap_finish_delta,
            baffle_delta,
            heat_shield_delta,
            bracket_delta,
            engraving_delta,
        ]
        .into_iter()
        .try_fold(0_i64, |acc, v| {
            acc.checked_add(v).ok_or(DomainError::ArithmeticOverflow)
        })
    }

    /// Menghitung selisih harga tambahan (Rupiah penuh `i64`) untuk rakitan knalpot utuh.
    pub fn addon_price_idr(&self, has_engraving: bool) -> Result<i64, DomainError> {
        self.validate()?;

        let header_delta: i64 = match (self.tier, self.header_type) {
            (ExhaustTier::StandarRacing, HeaderType::SlipOn) => 0,
            (ExhaustTier::StandarRacing, HeaderType::BendingStandard) => 0,
            (ExhaustTier::StandarRacing, HeaderType::PieCutTig) => 240_000,
            (ExhaustTier::FullSystemRacing, HeaderType::SlipOn) => 0,
            (ExhaustTier::FullSystemRacing, HeaderType::BendingStandard) => 220_000,
            (ExhaustTier::FullSystemRacing, HeaderType::PieCutTig) => 380_000,
        };
        let header_finish_delta: i64 = if self.header_type == HeaderType::SlipOn {
            0
        } else {
            self.header_finish_delta()
        };

        let silencer_total = self.silencer_addons_idr(has_engraving)?;
        header_delta
            .checked_add(header_finish_delta)
            .and_then(|v| v.checked_add(silencer_total))
            .ok_or(DomainError::ArithmeticOverflow)
    }

    /// Menghitung harga satuan efektif (`i64` IDR) baik untuk knalpot utuh maupun custom part eceran.
    pub fn unit_price_idr(&self, has_engraving: bool) -> Result<i64, DomainError> {
        self.validate()?;

        match self.scope {
            ExhaustScope::FullAssembly => self
                .tier
                .base_price_idr()
                .checked_add(self.addon_price_idr(has_engraving)?)
                .ok_or(DomainError::ArithmeticOverflow),
            ExhaustScope::SilencerOnly => {
                let base_silencer: i64 = match self.tier {
                    ExhaustTier::StandarRacing => 210_000,
                    ExhaustTier::FullSystemRacing => 520_000,
                };
                base_silencer
                    .checked_add(self.silencer_addons_idr(has_engraving)?)
                    .ok_or(DomainError::ArithmeticOverflow)
            }
            ExhaustScope::HeaderOnly => {
                let base_header: i64 = match (self.tier, self.header_type) {
                    (ExhaustTier::StandarRacing, HeaderType::BendingStandard) => 165_000,
                    (ExhaustTier::StandarRacing, HeaderType::PieCutTig) => 340_000,
                    (ExhaustTier::FullSystemRacing, HeaderType::BendingStandard) => 240_000,
                    (ExhaustTier::FullSystemRacing, HeaderType::PieCutTig) => 460_000,
                    (_, HeaderType::SlipOn) => {
                        return Err(DomainError::Validation(
                            "pesanan leher angsa wajib memilih tipe bending atau pie-cut TIG"
                                .to_string(),
                        ));
                    }
                };
                base_header
                    .checked_add(self.header_finish_delta())
                    .ok_or(DomainError::ArithmeticOverflow)
            }
            ExhaustScope::HeatShieldOnly => {
                let base_shield: i64 = match self.heat_shield {
                    HeatShieldType::OemCover => 85_000,
                    HeatShieldType::BlackMatte | HeatShieldType::SilverMetallic => 125_000,
                    HeatShieldType::CarbonLook => 165_000,
                    HeatShieldType::None => {
                        return Err(DomainError::Validation(
                            "pesanan tameng knalpot wajib memilih model tameng atau cover"
                                .to_string(),
                        ));
                    }
                };
                let engraving_delta: i64 = if has_engraving { 50_000 } else { 0 };
                base_shield
                    .checked_add(engraving_delta)
                    .ok_or(DomainError::ArithmeticOverflow)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StoneShape {
    RiverOval,
    #[default]
    AndesiteRect,
    MarbleRound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EngravingFill {
    #[default]
    NaturalFrost,
    GoldPaint,
    WhitePaint,
}

impl StoneShape {
    pub fn addon_price_idr(self) -> i64 {
        match self {
            Self::AndesiteRect => 0,
            Self::RiverOval => 20_000,
            Self::MarbleRound => 35_000,
        }
    }
}

impl EngravingFill {
    pub fn addon_price_idr(self) -> i64 {
        match self {
            Self::NaturalFrost => 0,
            Self::WhitePaint => 15_000,
            Self::GoldPaint => 25_000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExhaustBrief {
    pub vehicle_brand: String,
    pub vehicle_model: String,
    pub vehicle_year: u16,
    pub engine_cc: u16,
    pub system_type: String,
    pub material: String,
    pub inlet_mm: u16,
    pub sound_profile: String,
    pub db_killer: bool,
    pub exhaust_usage: String,
    #[serde(default)]
    pub parts: Option<ExhaustParts>,
    pub engraving_text: Option<String>,
    pub notes: Option<String>,
}

impl ExhaustBrief {
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.vehicle_brand.trim().is_empty() || self.vehicle_model.trim().is_empty() {
            return Err(DomainError::Validation(
                "merk dan tipe motor wajib diisi".to_string(),
            ));
        }
        if !(1970..=2030).contains(&self.vehicle_year) {
            return Err(DomainError::Validation(
                "tahun motor di luar rentang valid".to_string(),
            ));
        }
        if !(50..=2500).contains(&self.engine_cc) {
            return Err(DomainError::Validation(
                "kapasitas mesin (cc) harus antara 50–2500 cc".to_string(),
            ));
        }
        if !(20..=100).contains(&self.inlet_mm) {
            return Err(DomainError::Validation(
                "diameter inlet harus antara 20–100 mm".to_string(),
            ));
        }
        if let Some(parts) = &self.parts {
            parts.validate()?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlacementMm {
    pub x_mm: u32,
    pub y_mm: u32,
    pub width_mm: u32,
    pub height_mm: u32,
    pub rotation_deg: i16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngravingBrief {
    pub material_variant: String,
    pub engraving_method: String,
    #[serde(default)]
    pub stone_shape: Option<StoneShape>,
    #[serde(default)]
    pub engraving_fill: Option<EngravingFill>,
    pub placement: PlacementMm,
    pub engraving_text: Option<String>,
    pub notes: Option<String>,
}

impl EngravingBrief {
    pub fn validate_within_area(
        &self,
        area_width_mm: u32,
        area_height_mm: u32,
    ) -> Result<(), DomainError> {
        if self.material_variant.trim().is_empty() || self.engraving_method.trim().is_empty() {
            return Err(DomainError::Validation(
                "varian material dan metode grafir wajib diisi".to_string(),
            ));
        }
        if self.placement.width_mm == 0 || self.placement.height_mm == 0 {
            return Err(DomainError::Validation(
                "dimensi area desain harus lebih dari 0 mm".to_string(),
            ));
        }
        let right = self
            .placement
            .x_mm
            .checked_add(self.placement.width_mm)
            .ok_or(DomainError::ArithmeticOverflow)?;
        let bottom = self
            .placement
            .y_mm
            .checked_add(self.placement.height_mm)
            .ok_or(DomainError::ArithmeticOverflow)?;

        if right > area_width_mm || bottom > area_height_mm {
            return Err(DomainError::Validation(
                "posisi desain melampaui batas area grafir template".to_string(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_exhaust_and_engraving_briefs() {
        let parts = ExhaustParts {
            scope: ExhaustScope::FullAssembly,
            tier: ExhaustTier::FullSystemRacing,
            header_type: HeaderType::PieCutTig,
            header_finish: ExhaustFinish::SilverMetallic,
            silencer_shape: SilencerShape::Hexagonal,
            silencer_length_cm: 28,
            silencer_finish: ExhaustFinish::BlackMatte,
            end_cap_type: EndCapType::CarbonTip,
            end_cap_finish: ExhaustFinish::CarbonLook,
            baffle_type: BaffleType::Sarteng,
            heat_shield: HeatShieldType::BlackMatte,
            bracket_type: BracketType::StrapClamp,
        };
        assert_eq!(parts.addon_price_idr(true).unwrap(), 850_000);
        assert_eq!(parts.unit_price_idr(true).unwrap(), 1_700_000);

        let cms_parts = ExhaustParts {
            scope: ExhaustScope::FullAssembly,
            tier: ExhaustTier::StandarRacing,
            header_type: HeaderType::BendingStandard,
            header_finish: ExhaustFinish::SilverMetallic,
            silencer_shape: SilencerShape::Round,
            silencer_length_cm: 28,
            silencer_finish: ExhaustFinish::BlackMatte,
            end_cap_type: EndCapType::CopyCms,
            end_cap_finish: ExhaustFinish::SilverMetallic,
            baffle_type: BaffleType::SaranganFull,
            heat_shield: HeatShieldType::SilverMetallic,
            bracket_type: BracketType::MaticArm,
        };
        assert_eq!(cms_parts.addon_price_idr(false).unwrap(), 100_000);
        assert_eq!(cms_parts.unit_price_idr(false).unwrap(), 390_000);

        let silencer_only = ExhaustParts {
            scope: ExhaustScope::SilencerOnly,
            ..cms_parts.clone()
        };
        assert_eq!(silencer_only.unit_price_idr(false).unwrap(), 310_000);
        assert!(silencer_only.requires_mandatory_wood_crating());

        let header_only = ExhaustParts {
            scope: ExhaustScope::HeaderOnly,
            tier: ExhaustTier::StandarRacing,
            header_type: HeaderType::PieCutTig,
            header_finish: ExhaustFinish::TitaniumBurn,
            ..cms_parts.clone()
        };
        assert_eq!(header_only.unit_price_idr(false).unwrap(), 460_000);

        let invalid_header_only = ExhaustParts {
            header_type: HeaderType::SlipOn,
            ..header_only
        };
        assert!(invalid_header_only.unit_price_idr(false).is_err());

        let shield_only = ExhaustParts {
            scope: ExhaustScope::HeatShieldOnly,
            heat_shield: HeatShieldType::SilverMetallic,
            ..cms_parts
        };
        assert_eq!(shield_only.unit_price_idr(true).unwrap(), 175_000);
        assert!(!shield_only.requires_mandatory_wood_crating());

        let exhaust = ExhaustBrief {
            vehicle_brand: "Yamaha".to_string(),
            vehicle_model: "NMAX 155".to_string(),
            vehicle_year: 2023,
            engine_cc: 155,
            system_type: "full_system".to_string(),
            material: "stainless_304".to_string(),
            inlet_mm: 50,
            sound_profile: "bass_adem".to_string(),
            db_killer: true,
            exhaust_usage: "daily_street".to_string(),
            parts: Some(parts),
            engraving_text: Some("NMAX 07".to_string()),
            notes: None,
        };
        assert!(exhaust.validate().is_ok());

        let invalid_carbon_header = ExhaustParts {
            scope: ExhaustScope::FullAssembly,
            tier: ExhaustTier::StandarRacing,
            header_type: HeaderType::BendingStandard,
            header_finish: ExhaustFinish::CarbonLook,
            silencer_shape: SilencerShape::Round,
            silencer_length_cm: 28,
            silencer_finish: ExhaustFinish::SilverMetallic,
            end_cap_type: EndCapType::MoncongJenong,
            end_cap_finish: ExhaustFinish::SilverMetallic,
            baffle_type: BaffleType::BorBoran,
            heat_shield: HeatShieldType::None,
            bracket_type: BracketType::WeldedTab,
        };
        assert!(invalid_carbon_header.validate().is_err());

        let engraving = EngravingBrief {
            material_variant: "batu_andesit".to_string(),
            engraving_method: "co2_laser".to_string(),
            stone_shape: Some(StoneShape::RiverOval),
            engraving_fill: Some(EngravingFill::GoldPaint),
            placement: PlacementMm {
                x_mm: 10,
                y_mm: 10,
                width_mm: 100,
                height_mm: 80,
                rotation_deg: 0,
            },
            engraving_text: Some("Juara 1".to_string()),
            notes: None,
        };
        assert!(engraving.validate_within_area(150, 200).is_ok());
        assert!(engraving.validate_within_area(100, 200).is_err());
        assert_eq!(StoneShape::RiverOval.addon_price_idr(), 20_000);
        assert_eq!(EngravingFill::GoldPaint.addon_price_idr(), 25_000);
    }
}
