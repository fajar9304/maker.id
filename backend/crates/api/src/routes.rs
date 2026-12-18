use crate::error::AppError;
use axum::extract::Query;
use axum::http::{header, HeaderValue, Method};
use axum::routing::{get, post};
use axum::{Json, Router};
use maker_domain::brief::{EngravingFill, ExhaustParts, StoneShape};
use maker_domain::money::{estimate_price, PriceEstimateInput};
use maker_domain::ticket::{PackagingType, ProductCategory};
use maker_domain::DomainError;
use serde::{Deserialize, Serialize};
use tower_http::cors::CorsLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct AppState {
    pub db_connected: bool,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    db_connected: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateSummary {
    pub id: Uuid,
    pub category: ProductCategory,
    pub name: &'static str,
    pub slug: &'static str,
    pub retail_price_idr: i64,
    pub custom_branding_fee_idr: i64,
    pub wood_crating_fee_idr: i64,
    pub requires_wood_crating: bool,
    pub requires_proofing: bool,
    pub sla_days: i32,
}

#[derive(Debug, Deserialize)]
pub struct TemplateQuery {
    pub category: Option<ProductCategory>,
}

#[derive(Debug, Deserialize)]
pub struct PricingEstimateRequest {
    pub template_id: Uuid,
    pub qty: i32,
    pub packaging_type: PackagingType,
    #[serde(default)]
    pub requires_wood_crating: bool,
    #[serde(default)]
    pub exhaust_parts: Option<ExhaustParts>,
    #[serde(default)]
    pub has_engraving: bool,
    #[serde(default)]
    pub stone_shape: Option<StoneShape>,
    #[serde(default)]
    pub engraving_fill: Option<EngravingFill>,
}

#[derive(Debug, Serialize)]
pub struct PricingEstimateResponse {
    pub template_id: Uuid,
    pub unit_price_idr: i64,
    pub subtotal_idr: i64,
    pub packaging_fee_idr: i64,
    pub wood_crating_idr: i64,
    pub total_idr: i64,
    pub estimated_sla_days: i32,
}

// ponytail: seed katalog in-memory sampai koneksi DB dev aktif | trigger: implementasi migrasi & seed PostgreSQL
fn seed_templates() -> Vec<TemplateSummary> {
    vec![
        TemplateSummary {
            id: Uuid::from_u128(0x1111_1111_1111_1111_1111_1111_1111_1111),
            category: ProductCategory::Exhaust,
            name: "Knalpot Full System Stainless 304 Custom",
            slug: "knalpot-full-system-ss304-custom",
            retail_price_idr: 850_000,
            custom_branding_fee_idr: 20_000,
            wood_crating_fee_idr: 35_000,
            requires_wood_crating: true,
            requires_proofing: true,
            sla_days: 5,
        },
        TemplateSummary {
            id: Uuid::from_u128(0x2222_2222_2222_2222_2222_2222_2222_2222),
            category: ProductCategory::Engraving,
            name: "Plakat Batu Andesit Grafir Laser 15x20cm",
            slug: "plakat-batu-andesit-15x20",
            retail_price_idr: 175_000,
            custom_branding_fee_idr: 10_000,
            wood_crating_fee_idr: 25_000,
            requires_wood_crating: true,
            requires_proofing: false,
            sla_days: 3,
        },
    ]
}

pub fn build_router(state: AppState, cors_origin: &str) -> Router {
    let allowed_origins: Vec<HeaderValue> = cors_origin
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();

    let base_cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT]);

    let cors = if allowed_origins.is_empty() {
        base_cors
    } else {
        base_cors.allow_origin(allowed_origins)
    };

    Router::new()
        .route("/health", get(health_handler))
        .route("/api/v1/templates", get(list_templates))
        .route("/api/v1/pricing/estimate", post(estimate_pricing))
        .layer(RequestBodyLimitLayer::new(26 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

async fn health_handler(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "maker-api",
        db_connected: state.db_connected,
    })
}

async fn list_templates(Query(query): Query<TemplateQuery>) -> Json<Vec<TemplateSummary>> {
    let items = seed_templates()
        .into_iter()
        .filter(|t| query.category.is_none_or(|cat| t.category == cat))
        .collect();
    Json(items)
}

async fn estimate_pricing(
    Json(req): Json<PricingEstimateRequest>,
) -> Result<Json<PricingEstimateResponse>, AppError> {
    let tpl = seed_templates()
        .into_iter()
        .find(|t| t.id == req.template_id)
        .ok_or_else(|| AppError::not_found("TEMPLATE_NOT_FOUND", "template tidak ditemukan"))?;

    let discount_pct = if req.qty >= 20 {
        15
    } else if req.qty >= 5 {
        8
    } else {
        0
    };

    let (effective_unit_price_idr, mandatory_wood_crating): (i64, bool) = match tpl.category {
        ProductCategory::Exhaust => match &req.exhaust_parts {
            Some(parts) => (
                parts.unit_price_idr(req.has_engraving)?,
                tpl.requires_wood_crating && parts.requires_mandatory_wood_crating(),
            ),
            None => {
                let engraving_delta = if req.has_engraving { 50_000 } else { 0 };
                (
                    tpl.retail_price_idr
                        .checked_add(engraving_delta)
                        .ok_or(DomainError::ArithmeticOverflow)?,
                    tpl.requires_wood_crating,
                )
            }
        },
        ProductCategory::Engraving => {
            let shape_delta = req.stone_shape.map_or(0, StoneShape::addon_price_idr);
            let fill_delta = req.engraving_fill.map_or(0, EngravingFill::addon_price_idr);
            let unit = tpl
                .retail_price_idr
                .checked_add(shape_delta)
                .and_then(|v| v.checked_add(fill_delta))
                .ok_or(DomainError::ArithmeticOverflow)?;
            (unit, tpl.requires_wood_crating)
        }
    };

    let out = estimate_price(PriceEstimateInput {
        unit_price_idr: effective_unit_price_idr,
        qty: req.qty,
        discount_pct,
        packaging_type: req.packaging_type,
        custom_branding_fee_idr: tpl.custom_branding_fee_idr,
        requires_wood_crating: mandatory_wood_crating,
        request_wood_crating: req.requires_wood_crating,
        wood_crating_fee_idr: tpl.wood_crating_fee_idr,
    })?;

    Ok(Json(PricingEstimateResponse {
        template_id: tpl.id,
        unit_price_idr: out.unit_price_idr,
        subtotal_idr: out.subtotal_idr,
        packaging_fee_idr: out.packaging_fee_idr,
        wood_crating_idr: out.wood_crating_idr,
        total_idr: out.total_idr,
        estimated_sla_days: tpl.sla_days,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_and_templates_endpoints_work() {
        let app = build_router(AppState::default(), "http://localhost:5173");

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), axum::http::StatusCode::OK);

        let res_tpl = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/templates?category=exhaust")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_tpl.status(), axum::http::StatusCode::OK);

        let res_preflight = app
            .oneshot(
                Request::builder()
                    .method("OPTIONS")
                    .uri("/api/v1/pricing/estimate")
                    .header("origin", "http://localhost:5173")
                    .header("access-control-request-method", "POST")
                    .header("access-control-request-headers", "content-type")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_preflight.status(), axum::http::StatusCode::OK);
        assert_eq!(
            res_preflight
                .headers()
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok()),
            Some("http://localhost:5173")
        );
    }

    #[tokio::test]
    async fn pricing_estimate_validates_and_calculates() {
        let app = build_router(AppState::default(), "http://localhost:5173");

        let ok_body = serde_json::json!({
            "template_id": "22222222-2222-2222-2222-222222222222",
            "qty": 5,
            "packaging_type": "custom_branded",
            "requires_wood_crating": true
        });
        let res_ok = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/pricing/estimate")
                    .header("content-type", "application/json")
                    .body(Body::from(ok_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_ok.status(), axum::http::StatusCode::OK);

        let bad_body = serde_json::json!({
            "template_id": "22222222-2222-2222-2222-222222222222",
            "qty": 0,
            "packaging_type": "plain"
        });
        let res_bad = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/pricing/estimate")
                    .header("content-type", "application/json")
                    .body(Body::from(bad_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_bad.status(), axum::http::StatusCode::BAD_REQUEST);

        let modular_exhaust_body = serde_json::json!({
            "template_id": "11111111-1111-1111-1111-111111111111",
            "qty": 1,
            "packaging_type": "plain",
            "has_engraving": true,
            "exhaust_parts": {
                "header_type": "pie_cut_tig",
                "header_finish": "silver_metallic",
                "silencer_shape": "oval",
                "silencer_length_cm": 28,
                "silencer_finish": "black_matte",
                "end_cap_type": "slash_cut",
                "end_cap_finish": "silver_metallic",
                "bracket_type": "strap_clamp"
            }
        });
        let res_mod = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/pricing/estimate")
                    .header("content-type", "application/json")
                    .body(Body::from(modular_exhaust_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_mod.status(), axum::http::StatusCode::OK);

        let bad_carbon_header = serde_json::json!({
            "template_id": "11111111-1111-1111-1111-111111111111",
            "qty": 1,
            "packaging_type": "plain",
            "exhaust_parts": {
                "header_type": "bending_standard",
                "header_finish": "carbon_look",
                "silencer_shape": "round",
                "silencer_length_cm": 28,
                "silencer_finish": "silver_metallic",
                "end_cap_type": "conical",
                "end_cap_finish": "silver_metallic",
                "bracket_type": "welded_tab"
            }
        });
        let res_carbon = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/pricing/estimate")
                    .header("content-type", "application/json")
                    .body(Body::from(bad_carbon_header.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_carbon.status(), axum::http::StatusCode::BAD_REQUEST);

        let shield_only_body = serde_json::json!({
            "template_id": "11111111-1111-1111-1111-111111111111",
            "qty": 1,
            "packaging_type": "plain",
            "requires_wood_crating": false,
            "has_engraving": true,
            "exhaust_parts": {
                "scope": "heat_shield_only",
                "heat_shield": "silver_metallic"
            }
        });
        let res_shield = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/pricing/estimate")
                    .header("content-type", "application/json")
                    .body(Body::from(shield_only_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res_shield.status(), axum::http::StatusCode::OK);
    }
}
