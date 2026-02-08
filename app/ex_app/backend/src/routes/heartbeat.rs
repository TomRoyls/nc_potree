use axum::response::Json;
use tracing::info;

use crate::models::HealthStatus;

/// Health check endpoint
/// GET /heartbeat
/// Returns {"status": "ok"}
/// No authentication required
pub async fn handle() -> Json<HealthStatus> {
    info!("Health check requested");
    Json(HealthStatus::default())
}
