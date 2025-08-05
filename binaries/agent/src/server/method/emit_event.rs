use serde::{Deserialize, Serialize};
use sha3::Digest;

use crate::server::{errors::AppError, types::AppJson};

pub const RTMR3_PATH: &str = "/sys/class/misc/tdx_guest/measurements/rtmr3:sha384";

#[derive(Serialize, Deserialize)]
pub struct EmitEventPayload {
    pub event: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct EmitEventResponse {
    // Hex String
    pub rtmr: String,
}

// Hello handler that returns "world"
pub async fn handler(
    payload: AppJson<EmitEventPayload>,
) -> Result<AppJson<EmitEventResponse>, AppError> {
    let mut hasher = sha3::Sha3_384::new();
    hasher.update(payload.0.event);

    let hash: [u8; 48] = hasher.finalize().into();

    tokio::fs::write(RTMR3_PATH, hash)
        .await
        .map_err(|e| AppError::EmitEvent(e.to_string()))?;

    Ok(AppJson(EmitEventResponse {
        rtmr: "".to_string(),
    }))
}
