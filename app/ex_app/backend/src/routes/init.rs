use axum::extract::State;
use axum::response::IntoResponse;
use axum::response::Json;
use tracing::info;
use serde_json::json;

use crate::middleware::AppState;
use crate::models::InitResponse;

pub async fn handle(
    State(state): State<AppState>,
) -> impl IntoResponse {
    info!("Init endpoint called - ExApp registration with Nextcloud");

    Json(InitResponse {
        status: "ready".to_string(),
        message: Some("ExApp ready for Nextcloud AppAPI registration".to_string()),
        app_info: Some(json!({
            "app_id": "nc_potree",
            "version": "0.1.0",
            "name": "PointCloud Viewer",
            "host": "0.0.0.0:2345",
            "capabilities": ["convert", "cache", "view", "events"]
        })),
    })
}
