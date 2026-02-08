// Service tests
use tokio;

mod common;
use common::{test_config, temp_dir};

#[test]
fn test_ocs_meta_success() {
    let meta = nc_potree::services::ocs_client::OcsMeta::success();
    assert_eq!(meta.status, "ok");
    assert_eq!(meta.statuscode, 100);
    assert_eq!(meta.message, "OK");
}

#[test]
fn test_ocs_meta_error() {
    let meta = nc_potree::services::ocs_client::OcsMeta::error("Test error");
    assert_eq!(meta.status, "error");
    assert_eq!(meta.statuscode, 996);
    assert_eq!(meta.message, "Test error");
}

#[test]
fn test_file_action_registration() {
    let action = nc_potree::services::ocs_client::FileActionRegistration {
        name: "potree-view".to_string(),
        display_name: "View in 3D".to_string(),
        mime: Some("application/vnd.las".to_string()),
        extension: Some(vec![
            "las".to_string(),
            "laz".to_string(),
            "e57".to_string(),
            "potree.zip".to_string(),
        ]),
        permissions: 1,
        order: 10,
        icon: "icon-potree".to_string(),
        action_handler: "OCA\\PotreeViewer::openViewer".to_string(),
        action_handler_share: None,
        action_handler_url: Some("/index.php/apps/nc_potree/viewer".to_string()),
    };

    assert_eq!(action.name, "potree-view");
    assert_eq!(action.display_name, "View in 3D");
    assert_eq!(action.mime, Some("application/vnd.las".to_string()));
    assert_eq!(action.extension.unwrap().len(), 4);
    assert_eq!(action.permissions, 1);
    assert_eq!(action.order, 10);
    assert_eq!(action.icon, "icon-potree");
    assert_eq!(action.action_handler, "OCA\\PotreeViewer::openViewer");
}

#[test]
fn test_exapp_registration() {
    let registration = nc_potree::services::ocs_client::ExAppRegistration {
        name: "nc_potree".to_string(),
        version: "0.1.0".to_string(),
        enabled: true,
        scopes: vec![
            "files".to_string(),
            "file_actions".to_string(),
        ],
        routes: vec![
            "/heartbeat".to_string(),
            "/init".to_string(),
            "/enabled".to_string(),
            "/api/convert".to_string(),
            "/api/cache".to_string(),
            "/api/events/node_deleted".to_string(),
            "/api/viewer".to_string(),
            "/api/settings".to_string(),
        ],
    };

    assert_eq!(registration.name, "nc_potree");
    assert_eq!(registration.version, "0.1.0");
    assert_eq!(registration.enabled, true);
    assert_eq!(registration.scopes.len(), 2);
    assert_eq!(registration.routes.len(), 8);
}

#[test]
fn test_file_info() {
    let file_info = nc_potree::services::ocs_client::FileInfo {
        id: "file123".to_string(),
        name: "pointcloud.las".to_string(),
        mimetype: Some("application/vnd.las".to_string()),
        etag: Some("abc123".to_string()),
        favorite: false,
        permissions: 31,
        mtime: 1234567890,
        file_type: "file".to_string(),
        size: 1048576,
    };

    assert_eq!(file_info.id, "file123");
    assert_eq!(file_info.name, "pointcloud.las");
    assert_eq!(file_info.mimetype, Some("application/vnd.las".to_string()));
    assert_eq!(file_info.etag, Some("abc123".to_string()));
    assert_eq!(file_info.favorite, false);
    assert_eq!(file_info.permissions, 31);
    assert_eq!(file_info.mtime, 1234567890);
    assert_eq!(file_info.file_type, "file");
    assert_eq!(file_info.size, 1048576);
}

#[tokio::test]
async fn test_cache_service() {
    use std::fs;
    use std::path::Path;

    let temp = temp_dir();
    let cache_dir = temp.path().join("caches");
    fs::create_dir_all(&cache_dir).unwrap();

    let paths = nc_potree::utils::paths::Paths::new(temp.path().to_str().unwrap());
    let file_id = "test_file_123";

    // Test: Save metadata
    let metadata = nc_potree::models::CacheMetadata {
        file_id: file_id.to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        size_bytes: 1024,
        point_count: Some(1000000),
        format: "potree".to_string(),
        conversion_status: nc_potree::models::ConversionStatus::Completed,
    };

    let result = nc_potree::services::cache::CacheService::save_metadata(&paths, file_id, &metadata).await;
    assert!(result.is_ok());

    // Test: Get metadata
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, file_id).await;
    assert!(result.is_ok());

    if let Ok(Some(retrieved_metadata)) = result {
        assert_eq!(retrieved_metadata.file_id, metadata.file_id);
        assert_eq!(retrieved_metadata.size_bytes, metadata.size_bytes);
        assert_eq!(retrieved_metadata.format, metadata.format);
        matches!(retrieved_metadata.conversion_status, nc_potree::models::ConversionStatus::Completed);
    }

    // Test: Delete cache
    let result = nc_potree::services::cache::CacheService::delete_cache(&paths, file_id).await;
    assert!(result.is_ok());

    // Verify metadata was deleted
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, file_id).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn test_cache_service_cleanup_expired() {
    use std::fs;
    use std::path::Path;
    use serde_json::json;

    let temp = temp_dir();
    let cache_dir = temp.path().join("caches");
    fs::create_dir_all(&cache_dir).unwrap();

    let paths = nc_potree::utils::paths::Paths::new(temp.path().to_str().unwrap());

    // Create expired metadata (old timestamp)
    let old_timestamp = chrono::Utc::now().timestamp() - (31 * 86400); // 31 days ago

    let expired_metadata = nc_potree::models::CacheMetadata {
        file_id: "expired_file".to_string(),
        timestamp: old_timestamp,
        size_bytes: 1024,
        point_count: Some(1000000),
        format: "potree".to_string(),
        conversion_status: nc_potree::models::ConversionStatus::Completed,
    };

    let result = nc_potree::services::cache::CacheService::save_metadata(&paths, "expired_file", &expired_metadata).await;
    assert!(result.is_ok());

    // Create recent metadata (recent timestamp)
    let recent_metadata = nc_potree::models::CacheMetadata {
        file_id: "recent_file".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        size_bytes: 2048,
        point_count: Some(2000000),
        format: "potree".to_string(),
        conversion_status: nc_potree::models::ConversionStatus::Completed,
    };

    let result = nc_potree::services::cache::CacheService::save_metadata(&paths, "recent_file", &recent_metadata).await;
    assert!(result.is_ok());

    // Run cleanup with 30-day TTL
    let result = nc_potree::services::cache::CacheService::cleanup_expired(&paths, 30).await;
    assert!(result.is_ok());

    let deleted_count = result.unwrap();
    assert_eq!(deleted_count, 1); // Only expired file should be deleted

    // Verify expired file was deleted
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, "expired_file").await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());

    // Verify recent file still exists
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, "recent_file").await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_some());
}

#[test]
fn test_event_service_parse_file_path() {
    use nc_potree::services::events::EventService;

    // Test: Absolute path with leading slash
    let result = EventService::parse_file_path("/files/user/document.las");
    assert_eq!(result, "/files/user/document.las");

    // Test: Absolute path with trailing slash
    let result = EventService::parse_file_path("/files/user/document.las/");
    assert_eq!(result, "/files/user/document.las/");

    // Test: Relative path
    let result = EventService::parse_file_path("relative/path/file.txt");
    assert_eq!(result, "relative/path/file.txt");

    // Test: Empty path
    let result = EventService::parse_file_path("");
    assert_eq!(result, "");

    // Test: Path with mixed slashes
    let result = EventService::parse_file_path("\\files\\user\\document.las");
    assert_eq!(result, "\\files\\user\\document.las");
}

#[tokio::test]
async fn test_event_service_handle_node_deleted() {
    use std::fs;
    use std::path::Path;

    let temp = temp_dir();
    let cache_dir = temp.path().join("caches");
    fs::create_dir_all(&cache_dir).unwrap();

    let file_id = "test_delete_file";
    let pointcloud_dir = temp.path().join("pointclouds").join(file_id);
    fs::create_dir_all(&pointcloud_dir).unwrap();

    // Create a file in the pointcloud directory
    let test_file = pointcloud_dir.join("test.txt");
    fs::write(&test_file, "test data").unwrap();

    assert!(pointcloud_dir.exists());

    let paths = nc_potree::utils::paths::Paths::new(temp.path().to_str().unwrap());

    // Create cache metadata
    let metadata = nc_potree::models::CacheMetadata {
        file_id: file_id.to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        size_bytes: 1024,
        point_count: Some(1000000),
        format: "potree".to_string(),
        conversion_status: nc_potree::models::ConversionStatus::Completed,
    };

    let result = nc_potree::services::cache::CacheService::save_metadata(&paths, file_id, &metadata).await;
    assert!(result.is_ok());

    // Test: Handle node deleted event
    let config = test_config();
    let cache = nc_potree::services::cache::CacheService::new(&config);

    let result = nc_potree::services::events::EventService::handle_node_deleted(
        &config,
        &cache,
        file_id,
        "/files/user/document.las",
        "document.las",
    ).await;

    assert!(result.is_ok());

    // Verify cache directory was deleted
    assert!(!pointcloud_dir.exists());

    // Verify cache metadata was deleted
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, file_id).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[test]
fn test_paths() {
    let temp = temp_dir();
    let storage_path = temp.path().to_str().unwrap();

    let paths = nc_potree::utils::paths::Paths::new(storage_path);

    // Test: Get cache dir
    let cache_dir = paths.get_cache_dir("test_file");
    assert!(cache_dir.ends_with("caches/test_file"));

    // Test: Get pointcloud path
    let pointcloud_path = paths.get_pointcloud_path("test_file");
    assert!(pointcloud_path.ends_with("pointclouds/test_file"));

    // Test: Metadata file path
    let metadata_path = &paths.cache_metadata_file;
    assert!(metadata_path.ends_with("cache_metadata.json"));
}

#[test]
fn test_file_format_detection() {
    use nc_potree::utils::format::detect_format;

    // Test: LAS format
    let format = detect_format("file.las");
    assert_eq!(format, Some("las".to_string()));

    // Test: LAZ format
    let format = detect_format("file.laz");
    assert_eq!(format, Some("laz".to_string()));

    // Test: E57 format
    let format = detect_format("file.e57");
    assert_eq!(format, Some("e57".to_string()));

    // Test: Potree ZIP format
    let format = detect_format("file.potree.zip");
    assert_eq!(format, Some("potree.zip".to_string()));

    // Test: Unknown format
    let format = detect_format("file.unknown");
    assert_eq!(format, None);

    // Test: File without extension
    let format = detect_format("file");
    assert_eq!(format, None);
}
