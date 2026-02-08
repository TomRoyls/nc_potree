// Common test fixtures and utilities
use std::path::PathBuf;
use tempfile::TempDir;

/// Creates a temporary directory for testing
pub fn temp_dir() -> TempDir {
    TempDir::new().expect("Failed to create temp dir")
}

/// Creates a test AppConfig with default values
pub fn test_config() -> nc_potree::config::AppConfig {
    nc_potree::config::AppConfig {
        nextcloud_url: "http://localhost:8080".to_string(),
        app_id: "nc_potree_test".to_string(),
        app_secret: "test_secret".to_string(),
        app_version: "0.1.0".to_string(),
        host: "127.0.0.1".to_string(),
        port: 2345,
        persistent_storage: temp_dir().path().to_str().unwrap().to_string(),
        cache_duration_days: 30,
        conversion_max_size_gb: 10,
        sampling_method: nc_potree::config::SamplingMethod::Poisson,
    }
}

/// Creates test environment variables
pub fn set_test_env_vars() {
    std::env::set_var("NEXTCLOUD_URL", "http://localhost:8080");
    std::env::set_var("APP_ID", "nc_potree_test");
    std::env::set_var("APP_SECRET", "test_secret");
    std::env::set_var("APP_HOST", "127.0.0.1");
    std::env::set_var("APP_PORT", "2345");
    std::env::set_var("CACHE_DURATION_DAYS", "30");
    std::env::set_var("CONVERSION_MAX_SIZE_GB", "10");
    std::env::set_var("POTREE_SAMPLING_METHOD", "poisson");
}

/// Clears test environment variables
pub fn clear_test_env_vars() {
    std::env::remove_var("NEXTCLOUD_URL");
    std::env::remove_var("APP_ID");
    std::env::remove_var("APP_SECRET");
    std::env::remove_var("APP_HOST");
    std::env::remove_var("APP_PORT");
    std::env::remove_var("CACHE_DURATION_DAYS");
    std::env::remove_var("CONVERSION_MAX_SIZE_GB");
    std::env::remove_var("POTREE_SAMPLING_METHOD");
}
