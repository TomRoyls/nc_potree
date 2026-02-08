use axum::extract::Path;
use axum::response::IntoResponse;
use axum::response::Json;
use serde_json::json;
use tracing::info;

pub async fn handle(
    Path(file_id): Path<String>,
) -> impl IntoResponse {
    info!("Viewer requested for file: {}", file_id);
    Json(json!({
        "file_id": file_id.to_string(),
        "viewer_url": format!("/api/viewer/{}", file_id),
    }))
}
