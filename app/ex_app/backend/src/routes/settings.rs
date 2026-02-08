use axum::extract::State;
use axum::response::IntoResponse;
use axum::response::Json;
use serde::Deserialize;
use serde_json::json;
use tracing::info;

use crate::middleware::AppState;
use crate::models::EnabledResponse;

#[derive(Debug, Deserialize)]
pub struct SettingsUpdate {
    cache_duration_days: Option<u64>,
    conversion_max_size_gb: Option<u64>,
}

pub async fn get(
    State(state): State<AppState>,
) -> impl IntoResponse {
    info!("Settings GET endpoint called");
    let config = &state.config;

    Json(json!({
        "cacheDurationDays": config.cache_duration_days,
        "conversionMaxSizeGb": config.conversion_max_size_gb,
        "samplingMethod": config.sampling_method,
    }))
}

pub async fn put(
    State(_state): State<AppState>,
    Json(update): Json<SettingsUpdate>,
) -> impl IntoResponse {
    info!("Settings PUT endpoint called: {:?}", update);

    Json(EnabledResponse {
        status: "ok".to_string(),
        message: Some("Settings updated (stub)".to_string()),
    })
}
