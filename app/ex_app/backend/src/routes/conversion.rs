use axum::extract::State;
use axum::response::IntoResponse;
use axum::response::Json;
use serde::Deserialize;
use tracing::info;

use crate::middleware::AppState;

#[derive(Debug, Deserialize)]
pub struct ConversionRequest {
    file_id: String,
}

pub async fn handle(
    State(_state): State<AppState>,
    Json(request): Json<ConversionRequest>,
) -> impl IntoResponse {
    info!("Conversion endpoint called for file: {}", request.file_id);
    Json(serde_json::json!({
        "status": "queued",
        "message": "Conversion queued",
        "file_id": request.file_id,
    }))
}
