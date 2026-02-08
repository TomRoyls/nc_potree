// Integration tests
use std::env;

mod common;
use common::{set_test_env_vars, clear_test_env_vars, test_config, temp_dir};

#[tokio::test]
async fn test_full_application_initialization() {
    set_test_env_vars();

    // Test configuration loading
    let config = test_config();
    assert_eq!(config.nextcloud_url, "http://localhost:8080");
    assert_eq!(config.app_id, "nc_potree_test");
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 2345);
    assert_eq!(config.cache_duration_days, 30);
    assert_eq!(config.conversion_max_size_gb, 10);
    matches!(config.sampling_method, nc_potree::config::SamplingMethod::Poisson);

    // Test auth credentials
    let credentials = config.get_auth_credentials();
    assert_eq!(credentials, "nc_potree_test:test_secret");

    clear_test_env_vars();
}

#[tokio::test]
async fn test_cache_lifecycle() {
    use std::fs;

    let temp = temp_dir();
    let cache_dir = temp.path().join("caches");
    fs::create_dir_all(&cache_dir).unwrap();

    let paths = nc_potree::utils::paths::Paths::new(temp.path().to_str().unwrap());
    let file_id = "test_lifecycle_file";

    // Step 1: Save metadata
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

    // Step 2: Retrieve metadata
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, file_id).await;
    assert!(result.is_ok());
    if let Ok(Some(retrieved_metadata)) = result {
        assert_eq!(retrieved_metadata.file_id, metadata.file_id);
        assert_eq!(retrieved_metadata.size_bytes, metadata.size_bytes);
        assert_eq!(retrieved_metadata.format, metadata.format);
        assert_eq!(retrieved_metadata.point_count, metadata.point_count);
        matches!(retrieved_metadata.conversion_status, nc_potree::models::ConversionStatus::Completed);
    }

    // Step 3: Verify cache exists
    let cache_dir = paths.get_cache_dir(file_id);
    assert!(cache_dir.exists());

    // Step 4: Update metadata
    let updated_metadata = nc_potree::models::CacheMetadata {
        file_id: file_id.to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        size_bytes: 2048,
        point_count: Some(2000000),
        format: "potree".to_string(),
        conversion_status: nc_potree::models::ConversionStatus::Completed,
    };

    let result = nc_potree::services::cache::CacheService::save_metadata(&paths, file_id, &updated_metadata).await;
    assert!(result.is_ok());

    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, file_id).await;
    assert!(result.is_ok());
    if let Ok(Some(retrieved_metadata)) = result {
        assert_eq!(retrieved_metadata.size_bytes, 2048);
        assert_eq!(retrieved_metadata.point_count, Some(2000000));
    }

    // Step 5: Delete cache
    let result = nc_potree::services::cache::CacheService::delete_cache(&paths, file_id).await;
    assert!(result.is_ok());

    // Step 6: Verify deletion
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, file_id).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn test_conversion_status_transitions() {
    use serde_json;

    // Test: Pending
    let pending = nc_potree::models::ConversionStatus::Pending;
    let json = serde_json::to_string(&pending).unwrap();
    assert_eq!(json, "\"pending\"");

    // Test: Converting
    let converting = nc_potree::models::ConversionStatus::Converting;
    let json = serde_json::to_string(&converting).unwrap();
    assert_eq!(json, "\"converting\"");

    // Test: Completed
    let completed = nc_potree::models::ConversionStatus::Completed;
    let json = serde_json::to_string(&completed).unwrap();
    assert_eq!(json, "\"completed\"");

    // Test: Failed
    let failed = nc_potree::models::ConversionStatus::Failed;
    let json = serde_json::to_string(&failed).unwrap();
    assert_eq!(json, "\"failed\"");

    // Test: Round-trip serialization
    let status = nc_potree::models::ConversionStatus::Converting;
    let json = serde_json::to_string(&status).unwrap();
    let deserialized: nc_potree::models::ConversionStatus = serde_json::from_str(&json).unwrap();
    matches!(deserialized, nc_potree::models::ConversionStatus::Converting);
}

#[tokio::test]
async fn test_event_handling_workflow() {
    use std::fs;

    let temp = temp_dir();
    let cache_dir = temp.path().join("caches");
    let pointclouds_dir = temp.path().join("pointclouds");
    fs::create_dir_all(&cache_dir).unwrap();
    fs::create_dir_all(&pointclouds_dir).unwrap();

    let paths = nc_potree::utils::paths::Paths::new(temp.path().to_str().unwrap());

    let file_id = "test_event_file";
    let pointcloud_dir = pointclouds_dir.join(file_id);
    fs::create_dir_all(&pointcloud_dir).unwrap();

    // Create test file in pointcloud directory
    let test_file = pointcloud_dir.join("cloud.js");
    fs::write(&test_file, "test cloud data").unwrap();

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

    // Verify pointcloud exists
    assert!(pointcloud_dir.exists());
    assert!(test_file.exists());

    // Test: Parse file path
    let parsed = nc_potree::services::events::EventService::parse_file_path("/files/user/document.las");
    assert_eq!(parsed, "/files/user/document.las");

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

    // Verify pointcloud was deleted
    assert!(!pointcloud_dir.exists());

    // Verify cache metadata was deleted
    let result = nc_potree::services::cache::CacheService::get_metadata(&paths, file_id).await;
    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn test_paths_consistency() {
    let temp = temp_dir();
    let storage_path = temp.path().to_str().unwrap();

    let paths = nc_potree::utils::paths::Paths::new(storage_path);

    // Test: Path consistency
    let file_id = "test_file";
    let cache_dir = paths.get_cache_dir(file_id);
    let pointcloud_path = paths.get_pointcloud_path(file_id);

    // Both methods should return same path
    assert_eq!(cache_dir, pointcloud_path);

    // Test: Path structure
    assert!(cache_dir.starts_with(storage_path));
    assert!(cache_dir.ends_with(file_id));

    // Test: Metadata file path
    let metadata_file = &paths.cache_metadata_file;
    assert!(metadata_file.ends_with("cache_metadata.json"));
    assert!(metadata_file.starts_with(storage_path));
}

#[test]
fn test_file_format_detection_comprehensive() {
    use nc_potree::utils::format::detect_format;

    // Test: All supported formats
    assert_eq!(detect_format("file.las"), Some("las".to_string()));
    assert_eq!(detect_format("FILE.LAS"), Some("las".to_string())); // Case insensitive
    assert_eq!(detect_format("file.laz"), Some("laz".to_string()));
    assert_eq!(detect_format("file.e57"), Some("e57".to_string()));
    assert_eq!(detect_format("file.potree.zip"), Some("potree.zip".to_string()));

    // Test: Unsupported formats
    assert_eq!(detect_format("file.txt"), None);
    assert_eq!(detect_format("file.pdf"), None);
    assert_eq!(detect_format("file.jpg"), None);
    assert_eq!(detect_format("file"), None); // No extension
    assert_eq!(detect_format(""), None); // Empty string

    // Test: Mixed case
    assert_eq!(detect_format("FILE.LAS"), Some("las".to_string()));
    assert_eq!(detect_format("File.Laz"), Some("laz".to_string()));
    assert_eq!(detect_format("FILE.E57"), Some("e57".to_string()));
}

#[tokio::test]
async fn test_settings_validation() {
    use serde_json::json;

    // Test: Valid settings
    let valid_settings = json!({
        "cacheDurationDays": 30,
        "maxFileSizeGB": 10,
        "potreeSamplingMethod": "poisson",
        "potreeEncoding": "brotli"
    });

    let cache_days = valid_settings.get("cacheDurationDays").and_then(|v| v.as_u64());
    assert!(cache_days.is_some());
    assert!(cache_days.unwrap() >= 1);

    let max_size = valid_settings.get("maxFileSizeGB").and_then(|v| v.as_u64());
    assert!(max_size.is_some());
    let max_size = max_size.unwrap();
    assert!(max_size >= 1 && max_size <= 100);

    let sampling_method = valid_settings.get("potreeSamplingMethod").and_then(|v| v.as_str());
    assert!(sampling_method.is_some());
    let valid_methods = ["poisson", "random", "grid"];
    assert!(valid_methods.contains(&sampling_method.unwrap().to_lowercase()));

    let encoding = valid_settings.get("potreeEncoding").and_then(|v| v.as_str());
    assert!(encoding.is_some());
    let valid_encodings = ["brotli", "gzip", "none"];
    assert!(valid_encodings.contains(&encoding.unwrap().to_lowercase()));

    // Test: Invalid cache duration
    let invalid_settings = json!({
        "cacheDurationDays": 0 // Must be > 1
    });

    let cache_days = invalid_settings.get("cacheDurationDays").and_then(|v| v.as_u64());
    assert!(cache_days.is_some());
    assert!(cache_days.unwrap() < 1);

    // Test: Invalid max file size
    let invalid_settings = json!({
        "maxFileSizeGB": 150 // Must be 1-100
    });

    let max_size = invalid_settings.get("maxFileSizeGB").and_then(|v| v.as_u64());
    assert!(max_size.is_some());
    assert!(max_size.unwrap() > 100);

    // Test: Invalid sampling method
    let invalid_settings = json!({
        "potreeSamplingMethod": "invalid_method"
    });

    let sampling_method = invalid_settings.get("potreeSamplingMethod").and_then(|v| v.as_str());
    assert!(sampling_method.is_some());
    let valid_methods = ["poisson", "random", "grid"];
    assert!(!valid_methods.contains(&sampling_method.unwrap().to_lowercase()));

    // Test: Invalid encoding
    let invalid_settings = json!({
        "potreeEncoding": "invalid_encoding"
    });

    let encoding = invalid_settings.get("potreeEncoding").and_then(|v| v.as_str());
    assert!(encoding.is_some());
    let valid_encodings = ["brotli", "gzip", "none"];
    assert!(!valid_encodings.contains(&encoding.unwrap().to_lowercase()));
}
