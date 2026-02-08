use axum::extract::{Path, State};
use axum::response::IntoResponse;
use axum::response::Json;
use serde_json::json;
use tracing::info;

use crate::middleware::AppState;
use crate::models::CacheMetadata;

pub async fn handle_get(
    State(_state): State<AppState>,
    Path(file_id): Path<String>,
) -> impl IntoResponse {
    info!("Cache GET requested for file: {}", file_id);
    Json(CacheMetadata {
        file_id: file_id.to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        size_bytes: 0,
        point_count: None,
        format: "potree".to_string(),
        conversion_status: crate::models::ConversionStatus::Pending,
    })
}

pub async fn handle_delete(
    State(_state): State<AppState>,
    Path(file_id): Path<String>,
) -> impl IntoResponse {
    info!("Cache DELETE requested for file: {}", file_id);
    Json(json!({
        "file_id": file_id.to_string(),
        "status": "deleted",
    }))
}
