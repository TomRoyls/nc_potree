use axum::extract::{Query, State};
use axum::response::IntoResponse;
use axum::response::Json;
use serde::Deserialize;
use tracing::info;

use crate::middleware::AppState;
use crate::models::EnabledResponse;

#[derive(Debug, Deserialize)]
pub struct EnabledQuery {
    enabled: Option<bool>,
}

pub async fn handle(
    Query(query): Query<EnabledQuery>,
    State(_state): State<AppState>,
) -> impl IntoResponse {
    info!("Enabled endpoint called with enabled={:?}", query.enabled);
    Json(EnabledResponse {
        status: "ok".to_string(),
        message: Some("App status updated".to_string()),
    })
}
