use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use maker_domain::DomainError;
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub details: Option<Value>,
}

#[derive(Serialize)]
struct ErrorEnvelope<'a> {
    error: ErrorBody<'a>,
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: &'a Option<Value>,
    request_id: String,
}

impl AppError {
    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code,
            message: message.into(),
            details: None,
        }
    }

    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code,
            message: message.into(),
            details: None,
        }
    }
}

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::Validation(msg) => Self::bad_request("VALIDATION_ERROR", msg),
            DomainError::QcMediaRequired => Self {
                status: StatusCode::CONFLICT,
                code: "QC_MEDIA_REQUIRED",
                message: err.to_string(),
                details: None,
            },
            DomainError::InvalidTicketTransition { from, event } => Self {
                status: StatusCode::CONFLICT,
                code: "INVALID_TICKET_TRANSITION",
                message: err.to_string(),
                details: Some(
                    json!({ "from": format!("{from:?}"), "event": format!("{event:?}") }),
                ),
            },
            DomainError::ArithmeticOverflow | DomainError::UnbalancedLedger { .. } => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "FINANCIAL_INVARIANT_ERROR",
                message: err.to_string(),
                details: None,
            },
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let request_id = format!("req_{}", Uuid::new_v4().simple());
        let body = ErrorEnvelope {
            error: ErrorBody {
                code: self.code,
                message: &self.message,
                details: &self.details,
                request_id,
            },
        };
        (self.status, Json(body)).into_response()
    }
}
