// Model tests
use serde_json;

#[test]
fn test_health_status_default() {
    let status = nc_potree::models::HealthStatus::default();
    assert_eq!(status.status, "ok");
}

#[test]
fn test_health_status_serialization() {
    let status = nc_potree::models::HealthStatus::default();
    let json = serde_json::to_string(&status).unwrap();
    assert_eq!(json, "{\"status\":\"ok\"}");
}

#[test]
fn test_health_status_deserialization() {
    let json = "{\"status\":\"ok\"}";
    let status: nc_potree::models::HealthStatus = serde_json::from_str(json).unwrap();
    assert_eq!(status.status, "ok");
}

#[test]
fn test_init_response() {
    let response = nc_potree::models::InitResponse {
        status: "initialized".to_string(),
        message: Some("ExApp initialized successfully".to_string()),
    };

    assert_eq!(response.status, "initialized");
    assert_eq!(
        response.message,
        Some("ExApp initialized successfully".to_string())
    );
}

#[test]
fn test_init_response_serialization() {
    let response = nc_potree::models::InitResponse {
        status: "initialized".to_string(),
        message: Some("ExApp initialized successfully".to_string()),
    };

    let json = serde_json::to_string(&response).unwrap();
    assert!(json.contains("\"status\":\"initialized\""));
    assert!(json.contains("\"message\":\"ExApp initialized successfully\""));
}

#[test]
fn test_enabled_response() {
    let response = nc_potree::models::EnabledResponse {
        status: "enabled".to_string(),
        message: Some("ExApp APIs registered".to_string()),
    };

    assert_eq!(response.status, "enabled");
    assert_eq!(response.message, Some("ExApp APIs registered".to_string()));
}

#[test]
fn test_enabled_response_serialization() {
    let response = nc_potree::models::EnabledResponse {
        status: "enabled".to_string(),
        message: Some("ExApp APIs registered".to_string()),
    };

    let json = serde_json::to_string(&response).unwrap();
    assert!(json.contains("\"status\":\"enabled\""));
    assert!(json.contains("\"message\":\"ExApp APIs registered\""));
}

#[test]
fn test_error_response() {
    let error = nc_potree::models::ErrorResponse {
        error: "Test error message".to_string(),
    };

    assert_eq!(error.error, "Test error message");
}

#[test]
fn test_error_response_serialization() {
    let error = nc_potree::models::ErrorResponse {
        error: "Test error message".to_string(),
    };

    let json = serde_json::to_string(&error).unwrap();
    assert_eq!(json, "{\"error\":\"Test error message\"}");
}

#[test]
fn test_cache_metadata() {
    let metadata = nc_potree::models::CacheMetadata {
        file_id: "test_file_id".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        size_bytes: 1024,
        point_count: Some(1000000),
        format: "potree".to_string(),
        conversion_status: nc_potree::models::ConversionStatus::Completed,
    };

    assert_eq!(metadata.file_id, "test_file_id");
    assert_eq!(metadata.size_bytes, 1024);
    assert_eq!(metadata.point_count, Some(1000000));
    assert_eq!(metadata.format, "potree");
    matches!(
        metadata.conversion_status,
        nc_potree::models::ConversionStatus::Completed
    );
}

#[test]
fn test_cache_metadata_serialization() {
    let metadata = nc_potree::models::CacheMetadata {
        file_id: "test_file_id".to_string(),
        timestamp: 1234567890,
        size_bytes: 1024,
        point_count: Some(1000000),
        format: "potree".to_string(),
        conversion_status: nc_potree::models::ConversionStatus::Completed,
    };

    let json = serde_json::to_string(&metadata).unwrap();
    assert!(json.contains("\"file_id\":\"test_file_id\""));
    assert!(json.contains("\"timestamp\":1234567890"));
    assert!(json.contains("\"size_bytes\":1024"));
    assert!(json.contains("\"point_count\":1000000"));
    assert!(json.contains("\"format\":\"potree\""));
    assert!(json.contains("\"conversion_status\":\"completed\""));
}

#[test]
fn test_conversion_status_enum() {
    let pending = nc_potree::models::ConversionStatus::Pending;
    let json = serde_json::to_string(&pending).unwrap();
    assert_eq!(json, "\"pending\"");

    let converting = nc_potree::models::ConversionStatus::Converting;
    let json = serde_json::to_string(&converting).unwrap();
    assert_eq!(json, "\"converting\"");

    let completed = nc_potree::models::ConversionStatus::Completed;
    let json = serde_json::to_string(&completed).unwrap();
    assert_eq!(json, "\"completed\"");

    let failed = nc_potree::models::ConversionStatus::Failed;
    let json = serde_json::to_string(&failed).unwrap();
    assert_eq!(json, "\"failed\"");
}

#[test]
fn test_conversion_status_deserialization() {
    let pending: nc_potree::models::ConversionStatus = serde_json::from_str("\"pending\"").unwrap();
    matches!(pending, nc_potree::models::ConversionStatus::Pending);

    let converting: nc_potree::models::ConversionStatus =
        serde_json::from_str("\"converting\"").unwrap();
    matches!(converting, nc_potree::models::ConversionStatus::Converting);

    let completed: nc_potree::models::ConversionStatus =
        serde_json::from_str("\"completed\"").unwrap();
    matches!(completed, nc_potree::models::ConversionStatus::Completed);

    let failed: nc_potree::models::ConversionStatus = serde_json::from_str("\"failed\"").unwrap();
    matches!(failed, nc_potree::models::ConversionStatus::Failed);
}

#[test]
fn test_conversion_request() {
    let request = nc_potree::models::ConversionRequest {
        file_id: "test_file_123".to_string(),
        name: "pointcloud.las".to_string(),
        directory: "/files/user".to_string(),
        etag: "abc123".to_string(),
        mime: "application/vnd.las".to_string(),
        file_type: "file".to_string(),
        size: 1048576, // 1MB
        user_id: "user123".to_string(),
        instance_id: "instance456".to_string(),
    };

    assert_eq!(request.file_id, "test_file_123");
    assert_eq!(request.name, "pointcloud.las");
    assert_eq!(request.directory, "/files/user");
    assert_eq!(request.etag, "abc123");
    assert_eq!(request.mime, "application/vnd.las");
    assert_eq!(request.file_type, "file");
    assert_eq!(request.size, 1048576);
    assert_eq!(request.user_id, "user123");
    assert_eq!(request.instance_id, "instance456");
}

#[test]
fn test_conversion_request_serialization() {
    let request = nc_potree::models::ConversionRequest {
        file_id: "test_file_123".to_string(),
        name: "pointcloud.las".to_string(),
        directory: "/files/user".to_string(),
        etag: "abc123".to_string(),
        mime: "application/vnd.las".to_string(),
        file_type: "file".to_string(),
        size: 1048576,
        user_id: "user123".to_string(),
        instance_id: "instance456".to_string(),
    };

    let json = serde_json::to_string(&request).unwrap();
    assert!(json.contains("\"file_id\":\"test_file_123\""));
    assert!(json.contains("\"name\":\"pointcloud.las\""));
    assert!(json.contains("\"directory\":\"/files/user\""));
    assert!(json.contains("\"etag\":\"abc123\""));
    assert!(json.contains("\"mime\":\"application/vnd.las\""));
    assert!(json.contains("\"size\":1048576"));
    assert!(json.contains("\"user_id\":\"user123\""));
    assert!(json.contains("\"instance_id\":\"instance456\""));
}

#[test]
fn test_node_deleted_event() {
    let event = nc_potree::models::NodeDeletedEvent {
        event_type: "OCA\\Files::NodeDeletedEvent".to_string(),
        event_subtype: "delete".to_string(),
        event_data: nc_potree::models::NodeEventData {
            target: nc_potree::models::NodeTarget {
                fileid: "file123".to_string(),
                path: "/files/user/document.las".to_string(),
            },
        },
    };

    assert_eq!(event.event_type, "OCA\\Files::NodeDeletedEvent");
    assert_eq!(event.event_subtype, "delete");
    assert_eq!(event.event_data.target.fileid, "file123");
    assert_eq!(event.event_data.target.path, "/files/user/document.las");
}

#[test]
fn test_node_deleted_event_serialization() {
    let event = nc_potree::models::NodeDeletedEvent {
        event_type: "OCA\\Files::NodeDeletedEvent".to_string(),
        event_subtype: "delete".to_string(),
        event_data: nc_potree::models::NodeEventData {
            target: nc_potree::models::NodeTarget {
                fileid: "file123".to_string(),
                path: "/files/user/document.las".to_string(),
            },
        },
    };

    let json = serde_json::to_string(&event).unwrap();
    assert!(json.contains("\"event_type\":\"OCA\\\\Files::NodeDeletedEvent\""));
    assert!(json.contains("\"event_subtype\":\"delete\""));
    assert!(json.contains("\"fileid\":\"file123\""));
    assert!(json.contains("\"path\":\"/files/user/document.las\""));
}

#[test]
fn test_node_deleted_event_deserialization() {
    let json = r#"{
        "event_type": "OCA\\Files::NodeDeletedEvent",
        "event_subtype": "delete",
        "event_data": {
            "target": {
                "fileid": "file123",
                "path": "/files/user/document.las"
            }
        }
    }"#;

    let event: nc_potree::models::NodeDeletedEvent = serde_json::from_str(json).unwrap();
    assert_eq!(event.event_type, "OCA\\Files::NodeDeletedEvent");
    assert_eq!(event.event_subtype, "delete");
    assert_eq!(event.event_data.target.fileid, "file123");
    assert_eq!(event.event_data.target.path, "/files/user/document.las");
}
