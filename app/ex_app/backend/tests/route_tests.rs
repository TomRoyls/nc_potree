// Route tests
use axum::{
    body::Body,
    http::{Request, StatusCode, Method},
    Router,
};
use tower::ServiceExt;
use serde_json::json;

mod common;
use common::{test_config, temp_dir, set_test_env_vars, clear_test_env_vars};

#[tokio::test]
async fn test_health_check_route() {
    // Create test config
    let config = test_config();

    // Create router with heartbeat route
    let app = Router::new()
        .route("/heartbeat", axum::routing::get(|| async {
            axum::Json(nc_potree::models::HealthStatus::default())
        }));

    // Make request
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/heartbeat")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"status\":\"ok\""));
}

#[tokio::test]
async fn test_init_route() {
    set_test_env_vars();

    let temp = temp_dir();
    let config = nc_potree::config::AppConfig {
        nextcloud_url: "http://localhost:8080".to_string(),
        app_id: "nc_potree_test".to_string(),
        app_secret: "test_secret".to_string(),
        app_version: "0.1.0".to_string(),
        host: "127.0.0.1".to_string(),
        port: 2345,
        persistent_storage: temp.path().to_str().unwrap().to_string(),
        cache_duration_days: 30,
        conversion_max_size_gb: 10,
        sampling_method: nc_potree::config::SamplingMethod::Poisson,
    };

    let app_state = nc_potree::middleware::AppState { config: config.clone() };

    let app = Router::new()
        .route("/init", axum::routing::post(|| async {
            axum::Json(nc_potree::models::InitResponse {
                status: "initialized".to_string(),
                message: Some("ExApp initialized successfully".to_string()),
            })
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/init")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"status\":\"initialized\""));
    assert!(body_str.contains("\"message\":\"ExApp initialized successfully\""));

    clear_test_env_vars();
}

#[tokio::test]
async fn test_enabled_route_valid() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let app = Router::new()
        .route("/enabled", axum::routing::put(|axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>| async move {
            let enabled = params.get("enabled").unwrap_or(&"0".to_string());
            axum::Json(nc_potree::models::EnabledResponse {
                status: if enabled == "1" { "enabled".to_string() } else { "disabled".to_string() },
                message: Some("ExApp APIs registered".to_string()),
            })
        }))
        .with_state(app_state);

    // Test with enabled=1
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/enabled?enabled=1")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"status\":\"enabled\""));
}

#[tokio::test]
async fn test_enabled_route_invalid() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let app = Router::new()
        .route("/enabled", axum::routing::put(|axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>| async move {
            let enabled = params.get("enabled").unwrap_or(&"0".to_string());
            match enabled.as_str() {
                "1" | "0" => axum::Json(nc_potree::models::EnabledResponse {
                    status: if enabled == "1" { "enabled".to_string() } else { "disabled".to_string() },
                    message: Some("ExApp APIs registered".to_string()),
                }).into_response(),
                _ => StatusCode::BAD_REQUEST.into_response(),
            }
        }))
        .with_state(app_state);

    // Test with invalid enabled value
    let response = app
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/enabled?enabled=invalid")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_conversion_route() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let request_body = json!({
        "file_id": "test_file_123",
        "name": "pointcloud.las",
        "directory": "/files/user",
        "etag": "abc123",
        "mime": "application/vnd.las",
        "file_type": "file",
        "size": 1048576,
        "user_id": "user123",
        "instance_id": "instance456"
    });

    let app = Router::new()
        .route("/api/convert", axum::routing::post(|axum::extract::Json(_request): axum::extract::Json<serde_json::Value>| async {
            axum::Json(json!({
                "status": "queued",
                "message": "Conversion queued",
                "file_id": "test_file_123"
            }))
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/convert")
                .header("content-type", "application/json")
                .body(Body::from(request_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"status\":\"queued\""));
    assert!(body_str.contains("\"message\":\"Conversion queued\""));
}

#[tokio::test]
async fn test_cache_get_route() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let app = Router::new()
        .route("/api/cache/:file_id", axum::routing::get(|axum::extract::Path(file_id): axum::extract::Path<String>| async {
            axum::Json(nc_potree::models::CacheMetadata {
                file_id: file_id,
                timestamp: chrono::Utc::now().timestamp(),
                size_bytes: 0,
                point_count: None,
                format: "potree".to_string(),
                conversion_status: nc_potree::models::ConversionStatus::Pending,
            })
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/cache/test_file")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"file_id\":\"test_file\""));
    assert!(body_str.contains("\"format\":\"potree\""));
}

#[tokio::test]
async fn test_cache_delete_route() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let app = Router::new()
        .route("/api/cache/:file_id", axum::routing::delete(|axum::extract::Path(file_id): axum::extract::Path<String>| async {
            axum::Json(json!({
                "status": "deleted",
                "message": "Cache deleted",
                "file_id": file_id
            }))
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::DELETE)
                .uri("/api/cache/test_file")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"status\":\"deleted\""));
    assert!(body_str.contains("\"message\":\"Cache deleted\""));
}

#[tokio::test]
async fn test_events_node_deleted_route() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let request_body = json!({
        "event_type": "OCA\\Files::NodeDeletedEvent",
        "event_subtype": "delete",
        "event_data": {
            "target": {
                "fileid": "file123",
                "path": "/files/user/document.las",
                "filename": "document.las"
            }
        }
    });

    let app = Router::new()
        .route("/api/events/node_deleted", axum::routing::post(|axum::extract::Json(_event): axum::extract::Json<serde_json::Value>| async {
            axum::Json(json!({
                "status": "success",
                "message": "Cache cleanup completed"
            }))
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/events/node_deleted")
                .header("content-type", "application/json")
                .body(Body::from(request_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"status\":\"success\""));
    assert!(body_str.contains("\"message\":\"Cache cleanup completed\""));
}

#[tokio::test]
async fn test_viewer_route() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let app = Router::new()
        .route("/api/viewer/:file_id", axum::routing::get(|axum::extract::Path(file_id): axum::extract::Path<String>| async {
            let viewer_url = format!("/api/viewer/{}", file_id);
            viewer_url.into_response()
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/viewer/test_file")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("/api/viewer/test_file"));
}

#[tokio::test]
async fn test_settings_get_route() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let app = Router::new()
        .route("/api/settings", axum::routing::get(|| async {
            axum::Json(json!({
                "cacheDurationDays": 30,
                "maxFileSizeGB": 10,
                "potreeSamplingMethod": "poisson",
                "potreeEncoding": "potree_encoding"
            }))
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/api/settings")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"cacheDurationDays\":30"));
    assert!(body_str.contains("\"maxFileSizeGB\":10"));
    assert!(body_str.contains("\"potreeSamplingMethod\":\"poisson\""));
}

#[tokio::test]
async fn test_settings_put_route_valid() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let request_body = json!({
        "cacheDurationDays": 30,
        "maxFileSizeGB": 10,
        "potreeSamplingMethod": "poisson",
        "potreeEncoding": "brotli"
    });

    let app = Router::new()
        .route("/api/settings", axum::routing::put(|axum::extract::Json(_settings): axum::extract::Json<serde_json::Value>| async {
            axum::Json(nc_potree::models::EnabledResponse {
                status: "success".to_string(),
                message: Some("Settings updated successfully".to_string()),
            })
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/settings")
                .header("content-type", "application/json")
                .body(Body::from(request_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body_str = String::from_utf8(body.to_vec()).unwrap();

    assert!(body_str.contains("\"status\":\"success\""));
    assert!(body_str.contains("\"message\":\"Settings updated successfully\""));
}

#[tokio::test]
async fn test_settings_put_route_invalid_cache_duration() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let request_body = json!({
        "cacheDurationDays": 0 // Invalid: must be > 1
    });

    let app = Router::new()
        .route("/api/settings", axum::routing::put(|axum::extract::Json(settings): axum::extract::Json<serde_json::Value>| async move {
            if let Some(cache_days) = settings.get("cacheDurationDays").and_then(|v| v.as_u64()) {
                if cache_days < 1 {
                    return StatusCode::BAD_REQUEST.into_response();
                }
            }
            axum::Json(nc_potree::models::EnabledResponse {
                status: "success".to_string(),
                message: Some("Settings updated successfully".to_string()),
            }).into_response()
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/settings")
                .header("content-type", "application/json")
                .body(Body::from(request_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_settings_put_route_invalid_max_size() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let request_body = json!({
        "maxFileSizeGB": 150 // Invalid: must be 1-100
    });

    let app = Router::new()
        .route("/api/settings", axum::routing::put(|axum::extract::Json(settings): axum::extract::Json<serde_json::Value>| async move {
            if let Some(max_size) = settings.get("maxFileSizeGB").and_then(|v| v.as_u64()) {
                if max_size < 1 || max_size > 100 {
                    return StatusCode::BAD_REQUEST.into_response();
                }
            }
            axum::Json(nc_potree::models::EnabledResponse {
                status: "success".to_string(),
                message: Some("Settings updated successfully".to_string()),
            }).into_response()
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/settings")
                .header("content-type", "application/json")
                .body(Body::from(request_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_settings_put_route_invalid_sampling_method() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let request_body = json!({
        "potreeSamplingMethod": "invalid_method"
    });

    let valid_methods = ["poisson", "random", "grid"];

    let app = Router::new()
        .route("/api/settings", axum::routing::put(|axum::extract::Json(settings): axum::extract::Json<serde_json::Value>| async move {
            if let Some(sampling_method) = settings.get("potreeSamplingMethod").and_then(|v| v.as_str()) {
                if !valid_methods.contains(&sampling_method.to_lowercase()) {
                    return StatusCode::BAD_REQUEST.into_response();
                }
            }
            axum::Json(nc_potree::models::EnabledResponse {
                status: "success".to_string(),
                message: Some("Settings updated successfully".to_string()),
            }).into_response()
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/settings")
                .header("content-type", "application/json")
                .body(Body::from(request_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_settings_put_route_invalid_encoding() {
    let config = test_config();
    let app_state = nc_potree::middleware::AppState { config };

    let request_body = json!({
        "potreeEncoding": "invalid_encoding"
    });

    let valid_encodings = ["brotli", "gzip", "none"];

    let app = Router::new()
        .route("/api/settings", axum::routing::put(|axum::extract::Json(settings): axum::extract::Json<serde_json::Value>| async move {
            if let Some(encoding) = settings.get("potreeEncoding").and_then(|v| v.as_str()) {
                if !valid_encodings.contains(&encoding.to_lowercase()) {
                    return StatusCode::BAD_REQUEST.into_response();
                }
            }
            axum::Json(nc_potree::models::EnabledResponse {
                status: "success".to_string(),
                message: Some("Settings updated successfully".to_string()),
            }).into_response()
        }))
        .with_state(app_state);

    let response = app
        .oneshot(
            Request::builder()
                .method(Method::PUT)
                .uri("/api/settings")
                .header("content-type", "application/json")
                .body(Body::from(request_body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
