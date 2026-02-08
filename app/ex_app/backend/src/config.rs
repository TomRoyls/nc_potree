use serde::{Deserialize, Serialize};
use std::env;
use std::str::FromStr;

use dotenvy;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub nextcloud_url: String,
    pub app_id: String,
    pub app_secret: String,
    pub app_version: String,
    pub host: String,
    pub port: u16,
    pub persistent_storage: String,
    pub cache_duration_days: u64,
    pub conversion_max_size_gb: u64,
    pub sampling_method: SamplingMethod,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SamplingMethod {
    Poisson,
    PoissonAverage,
    Random,
}

impl FromStr for SamplingMethod {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "poisson" => Ok(SamplingMethod::Poisson),
            "poisson_average" => Ok(SamplingMethod::PoissonAverage),
            "random" => Ok(SamplingMethod::Random),
            _ => Err(format!("Invalid sampling method: {}", s)),
        }
    }
}

impl AppConfig {
    pub async fn from_env() -> anyhow::Result<Self> {
        // Load .env from backend directory to ensure it's always found
        dotenvy::dotenv().ok();

        Ok(Self {
            nextcloud_url: env::var("NEXTCLOUD_URL")
                .map_err(|e| anyhow::anyhow!("NEXTCLOUD_URL not set: {}", e))?,
            app_id: env::var("APP_ID")
                .unwrap_or_else(|_| "nc_potree".to_string()),
            app_secret: env::var("APP_SECRET")
                .map_err(|e| anyhow::anyhow!("APP_SECRET not set: {}", e))?,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            host: env::var("APP_HOST")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("APP_PORT")
                .unwrap_or_else(|_| "2345".to_string())
                .parse()
                .map_err(|e| anyhow::anyhow!("Invalid APP_PORT: {}", e))?,
            persistent_storage: env::var("APP_PERSISTENT_STORAGE")
                .unwrap_or_else(|_| "/nc_app_nc_potree_data".to_string()),
            cache_duration_days: env::var("CACHE_DURATION_DAYS")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .map_err(|e| anyhow::anyhow!("Invalid CACHE_DURATION_DAYS: {}", e))?,
            conversion_max_size_gb: env::var("CONVERSION_MAX_SIZE_GB")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .map_err(|e| anyhow::anyhow!("Invalid CONVERSION_MAX_SIZE_GB: {}", e))?,
            sampling_method: env::var("POTREE_SAMPLING_METHOD")
                .unwrap_or_else(|_| "poisson".to_string())
                .parse()
                .map_err(|e| anyhow::anyhow!("Invalid POTREE_SAMPLING_METHOD: {}", e))?,
        })
    }

    pub fn get_auth_credentials(&self) -> String {
        format!("{}:{}", self.app_id, self.app_secret)
    }
}
