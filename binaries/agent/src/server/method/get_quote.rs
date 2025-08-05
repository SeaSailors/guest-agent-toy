use attest::types::RawReport;
use serde::{Deserialize, Serialize};

use crate::server::{errors::AppError, types::AppJson};

#[derive(Serialize, Deserialize)]
pub struct AttestQuotePayload {
    pub report_data: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct AttestQuoteResponse {
    pub quote: Vec<u8>,
}

// Hello handler that returns "world"
pub async fn handler(
    payload: AppJson<AttestQuotePayload>,
) -> Result<AppJson<AttestQuoteResponse>, AppError> {
    let payload_report = payload.0.report_data;
    if payload_report.len() > 64 {
        return Err(AppError::InvalidReportData(
            "report data length exceed 64".to_string(),
        ));
    }

    let mut buf = [0u8; 64];
    buf[0..payload_report.len()].copy_from_slice(&payload_report);

    let report = RawReport::new(buf);
    let quote = attest::get_quote(report)?;

    let resp = AttestQuoteResponse {
        quote: quote.to_bytes(),
    };

    Ok(AppJson(resp))
}
