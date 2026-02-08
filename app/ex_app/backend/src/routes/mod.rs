pub mod heartbeat;
pub mod settings;
pub mod init;
pub mod enabled;
pub mod conversion;
pub mod cache;
pub mod events;
pub mod viewer;

pub use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json, Response},
    routing::{get, put, post, delete},
    Router,
};
use tower_http::cors::CorsLayer;

use crate::config::AppConfig;
use crate::middleware::AppState;

pub fn create_router(config: AppConfig) -> Router {
    let app_state = AppState { config };
    let cors = CorsLayer::permissive();

    Router::new()
        .route("/heartbeat", get(heartbeat::handle))
        .route("/init", post(init::handle))
        .route("/enabled", put(enabled::handle))
        .route("/api/convert", post(conversion::handle))
        .route("/api/cache/:file_id", get(cache::handle_get))
        .route("/api/cache/:file_id", delete(cache::handle_delete))
        .route("/api/events/node_deleted", post(events::handle_node_deleted))
        .route("/api/viewer/:file_id", get(viewer::handle))
        .route("/api/settings", get(settings::get))
        .route("/api/settings", put(settings::put))
        .layer(cors)
        .with_state(app_state)
}
