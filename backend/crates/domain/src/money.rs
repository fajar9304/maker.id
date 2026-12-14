use crate::ticket::PackagingType;
use crate::DomainError;
use serde::{Deserialize, Serialize};

/// Input kalkulasi estimasi harga dalam satuan Rupiah penuh (`i64`).
#[derive(Debug, Clone, Deserialize)]
pub struct PriceEstimateInput {
    pub unit_price_idr: i64,
    pub qty: i32,
    pub discount_pct: u8,
    pub packaging_type: PackagingType,
    pub custom_branding_fee_idr: i64,
    pub requires_wood_crating: bool,
    pub request_wood_crating: bool,
    pub wood_crating_fee_idr: i64,
}

/// Rincian hasil kalkulasi harga.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PriceEstimateOutput {
    pub unit_price_idr: i64,
    pub qty: i32,
    pub discount_pct: u8,
    pub subtotal_idr: i64,
    pub packaging_fee_idr: i64,
    pub wood_crating_idr: i64,
    pub total_idr: i64,
}

/// Menghitung estimasi harga dengan aritmetika integer aman (`checked_*`), tanpa `f32`/`f64`.
pub fn estimate_price(input: PriceEstimateInput) -> Result<PriceEstimateOutput, DomainError> {
    if input.unit_price_idr < 0
        || input.custom_branding_fee_idr < 0
        || input.wood_crating_fee_idr < 0
    {
        return Err(DomainError::Validation(
            "nominal harga tidak boleh negatif".to_string(),
        ));
    }
    if input.qty <= 0 {
        return Err(DomainError::Validation("qty minimal 1".to_string()));
    }
    if input.discount_pct > 90 {
        return Err(DomainError::Validation("diskon maksimal 90%".to_string()));
    }

    let gross_subtotal = input
        .unit_price_idr
        .checked_mul(i64::from(input.qty))
        .ok_or(DomainError::ArithmeticOverflow)?;

    let factor = i64::from(100_u8.saturating_sub(input.discount_pct));
    let subtotal_idr = gross_subtotal
        .checked_mul(factor)
        .ok_or(DomainError::ArithmeticOverflow)?
        / 100;

    let packaging_fee_idr = match input.packaging_type {
        PackagingType::Plain | PackagingType::MakerBranded => 0,
        PackagingType::CustomBranded => input
            .custom_branding_fee_idr
            .checked_mul(i64::from(input.qty))
            .ok_or(DomainError::ArithmeticOverflow)?,
    };

    let apply_crating = input.requires_wood_crating || input.request_wood_crating;
    let wood_crating_idr = if apply_crating {
        input.wood_crating_fee_idr
    } else {
        0
    };

    let total_idr = subtotal_idr
        .checked_add(packaging_fee_idr)
        .and_then(|v| v.checked_add(wood_crating_idr))
        .ok_or(DomainError::ArithmeticOverflow)?;

    Ok(PriceEstimateOutput {
        unit_price_idr: input.unit_price_idr,
        qty: input.qty,
        discount_pct: input.discount_pct,
        subtotal_idr,
        packaging_fee_idr,
        wood_crating_idr,
        total_idr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimate_plain_with_discount_and_required_crating() {
        let out = estimate_price(PriceEstimateInput {
            unit_price_idr: 250_000,
            qty: 4,
            discount_pct: 10,
            packaging_type: PackagingType::Plain,
            custom_branding_fee_idr: 15_000,
            requires_wood_crating: true,
            request_wood_crating: false,
            wood_crating_fee_idr: 35_000,
        })
        .unwrap();

        assert_eq!(out.subtotal_idr, 900_000);
        assert_eq!(out.packaging_fee_idr, 0);
        assert_eq!(out.wood_crating_idr, 35_000);
        assert_eq!(out.total_idr, 935_000);
    }

    #[test]
    fn estimate_custom_branded_charges_per_unit() {
        let out = estimate_price(PriceEstimateInput {
            unit_price_idr: 100_000,
            qty: 3,
            discount_pct: 0,
            packaging_type: PackagingType::CustomBranded,
            custom_branding_fee_idr: 5_000,
            requires_wood_crating: false,
            request_wood_crating: false,
            wood_crating_fee_idr: 25_000,
        })
        .unwrap();

        assert_eq!(out.packaging_fee_idr, 15_000);
        assert_eq!(out.wood_crating_idr, 0);
        assert_eq!(out.total_idr, 315_000);
    }

    #[test]
    fn rejects_overflow_and_zero_qty() {
        let err_qty = estimate_price(PriceEstimateInput {
            unit_price_idr: 100_000,
            qty: 0,
            discount_pct: 0,
            packaging_type: PackagingType::Plain,
            custom_branding_fee_idr: 0,
            requires_wood_crating: false,
            request_wood_crating: false,
            wood_crating_fee_idr: 0,
        })
        .unwrap_err();
        assert!(matches!(err_qty, DomainError::Validation(_)));

        let err_ovf = estimate_price(PriceEstimateInput {
            unit_price_idr: i64::MAX,
            qty: 2,
            discount_pct: 0,
            packaging_type: PackagingType::Plain,
            custom_branding_fee_idr: 0,
            requires_wood_crating: false,
            request_wood_crating: false,
            wood_crating_fee_idr: 0,
        })
        .unwrap_err();
        assert_eq!(err_ovf, DomainError::ArithmeticOverflow);
    }
}
