use axum::Json;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Serialize, Deserialize)]
pub struct HelloResponse {
    message: String,
}

// Hello handler that returns "world"
pub async fn handler() -> Json<HelloResponse> {
    info!("Received hello request");
    Json(HelloResponse {
        message: "world".to_string(),
    })
}
