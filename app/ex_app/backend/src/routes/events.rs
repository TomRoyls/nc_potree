use axum::extract::State;
use axum::response::IntoResponse;
use axum::response::Json;
use serde_json::json;
use tracing::info;

use crate::middleware::AppState;

pub async fn handle_node_deleted(
    State(_state): State<AppState>,
    _event: Json<serde_json::Value>,
) -> impl IntoResponse {
    info!("Node deleted event received");
    Json(json!({
        "status": "ok",
        "message": "Event processed",
    }))
}
