use attest::errors::AttestationError;
use axum::{
    extract::rejection::JsonRejection,
    http::status::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::server::types::AppJson;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("rejection {0}")]
    JsonRejection(#[from] JsonRejection),

    #[error("invalid report data {0}")]
    InvalidReportData(String),

    #[error("attestation {0}")]
    Attestation(#[from] AttestationError),

    #[error("emit event {0}")]
    EmitEvent(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        #[derive(Serialize)]
        struct ErrorResponse {
            message: String,
        }

        let (status, message) = match self {
            AppError::JsonRejection(rejection) => (rejection.status(), rejection.body_text()),
            AppError::InvalidReportData(reason) => (StatusCode::BAD_REQUEST, reason),
            AppError::Attestation(att_err) => {
                (StatusCode::INTERNAL_SERVER_ERROR, att_err.to_string())
            }
            AppError::EmitEvent(reason) => (StatusCode::INTERNAL_SERVER_ERROR, reason),
        };

        (status, AppJson(ErrorResponse { message })).into_response()
    }
}
