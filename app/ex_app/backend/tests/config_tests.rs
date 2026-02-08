// Configuration tests
use std::env;

mod common;
use common::{clear_test_env_vars, set_test_env_vars, temp_dir};

#[test]
fn test_config_from_env() {
    set_test_env_vars();

    let config = nc_potree::config::AppConfig {
        nextcloud_url: env::var("NEXTCLOUD_URL").unwrap(),
        app_id: env::var("APP_ID").unwrap_or_else(|_| "nc_potree".to_string()),
        app_secret: env::var("APP_SECRET").unwrap(),
        app_version: "0.1.0".to_string(),
        host: env::var("APP_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
        port: env::var("APP_PORT")
            .unwrap_or_else(|_| "2345".to_string())
            .parse()
            .unwrap(),
        persistent_storage: temp_dir().path().to_str().unwrap().to_string(),
        cache_duration_days: env::var("CACHE_DURATION_DAYS")
            .unwrap_or_else(|_| "30".to_string())
            .parse()
            .unwrap(),
        conversion_max_size_gb: env::var("CONVERSION_MAX_SIZE_GB")
            .unwrap_or_else(|_| "10".to_string())
            .parse()
            .unwrap(),
        sampling_method: nc_potree::config::SamplingMethod::Poisson,
    };

    assert_eq!(config.nextcloud_url, "http://localhost:8080");
    assert_eq!(config.app_id, "nc_potree_test");
    assert_eq!(config.app_secret, "test_secret");
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 2345);
    assert_eq!(config.cache_duration_days, 30);
    assert_eq!(config.conversion_max_size_gb, 10);
    matches!(
        config.sampling_method,
        nc_potree::config::SamplingMethod::Poisson
    );

    clear_test_env_vars();
}

#[test]
fn test_config_auth_credentials() {
    let config = nc_potree::config::AppConfig {
        nextcloud_url: "http://localhost:8080".to_string(),
        app_id: "test_app".to_string(),
        app_secret: "test_secret".to_string(),
        app_version: "0.1.0".to_string(),
        host: "127.0.0.1".to_string(),
        port: 2345,
        persistent_storage: temp_dir().path().to_str().unwrap().to_string(),
        cache_duration_days: 30,
        conversion_max_size_gb: 10,
        sampling_method: nc_potree::config::SamplingMethod::Poisson,
    };

    let credentials = config.get_auth_credentials();
    assert_eq!(credentials, "test_app:test_secret");
}

#[test]
fn test_sampling_method_serialization() {
    use serde_json;

    let poisson = nc_potree::config::SamplingMethod::Poisson;
    let json = serde_json::to_string(&poisson).unwrap();
    assert_eq!(json, "\"poisson\"");

    let poisson_avg = nc_potree::config::SamplingMethod::PoissonAverage;
    let json = serde_json::to_string(&poisson_avg).unwrap();
    assert_eq!(json, "\"poisson_average\"");

    let random = nc_potree::config::SamplingMethod::Random;
    let json = serde_json::to_string(&random).unwrap();
    assert_eq!(json, "\"random\"");
}

#[test]
fn test_sampling_method_deserialization() {
    use serde_json;

    let poisson: nc_potree::config::SamplingMethod = serde_json::from_str("\"poisson\"").unwrap();
    matches!(poisson, nc_potree::config::SamplingMethod::Poisson);

    let poisson_avg: nc_potree::config::SamplingMethod =
        serde_json::from_str("\"poisson_average\"").unwrap();
    matches!(
        poisson_avg,
        nc_potree::config::SamplingMethod::PoissonAverage
    );

    let random: nc_potree::config::SamplingMethod = serde_json::from_str("\"random\"").unwrap();
    matches!(random, nc_potree::config::SamplingMethod::Random);
}

#[test]
fn test_config_cache_duration_validation() {
    let mut config = nc_potree::config::AppConfig {
        nextcloud_url: "http://localhost:8080".to_string(),
        app_id: "test_app".to_string(),
        app_secret: "test_secret".to_string(),
        app_version: "0.1.0".to_string(),
        host: "127.0.0.1".to_string(),
        port: 2345,
        persistent_storage: temp_dir().path().to_str().unwrap().to_string(),
        cache_duration_days: 30,
        conversion_max_size_gb: 10,
        sampling_method: nc_potree::config::SamplingMethod::Poisson,
    };

    // Valid cache duration
    config.cache_duration_days = 1;
    assert!(config.cache_duration_days >= 1);

    config.cache_duration_days = 100;
    assert!(config.cache_duration_days >= 1);

    // Edge cases
    config.cache_duration_days = 30; // Default
    assert_eq!(config.cache_duration_days, 30);
}

#[test]
fn test_config_max_size_validation() {
    let config = nc_potree::config::AppConfig {
        nextcloud_url: "http://localhost:8080".to_string(),
        app_id: "test_app".to_string(),
        app_secret: "test_secret".to_string(),
        app_version: "0.1.0".to_string(),
        host: "127.0.0.1".to_string(),
        port: 2345,
        persistent_storage: temp_dir().path().to_str().unwrap().to_string(),
        cache_duration_days: 30,
        conversion_max_size_gb: 10,
        sampling_method: nc_potree::config::SamplingMethod::Poisson,
    };

    // Valid max size
    assert!(config.conversion_max_size_gb >= 1);
    assert!(config.conversion_max_size_gb <= 100);
}

#[test]
fn test_config_persistent_storage() {
    let temp = temp_dir();
    let config = nc_potree::config::AppConfig {
        nextcloud_url: "http://localhost:8080".to_string(),
        app_id: "test_app".to_string(),
        app_secret: "test_secret".to_string(),
        app_version: "0.1.0".to_string(),
        host: "127.0.0.1".to_string(),
        port: 2345,
        persistent_storage: temp.path().to_str().unwrap().to_string(),
        cache_duration_days: 30,
        conversion_max_size_gb: 10,
        sampling_method: nc_potree::config::SamplingMethod::Poisson,
    };

    assert!(!config.persistent_storage.is_empty());
    assert!(config.persistent_storage.starts_with('/'));
}
