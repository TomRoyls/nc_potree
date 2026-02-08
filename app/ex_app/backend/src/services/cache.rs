use crate::config::AppConfig;
use anyhow::Result;
use serde_json::Value;
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::info;

pub struct CacheService {
    base_dir: PathBuf,
    metadata_file: PathBuf,
}

impl CacheService {
    pub fn new(config: &AppConfig) -> Self {
        let base_dir = PathBuf::from(&config.persistent_storage);
        let metadata_file = base_dir.join("cache_metadata.json");

        Self {
            base_dir,
            metadata_file,
        }
    }

    pub async fn get_metadata(&self, file_id: &str) -> Result<Option<CacheEntry>> {
        if !self.metadata_file.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&self.metadata_file).await?;
        let cache_data: Value = serde_json::from_str(&content)?;

        if let Some(entries) = cache_data.get("caches").and_then(|v| v.as_object()) {
            if let Some(entry) = entries.get(file_id).and_then(|v| v.as_object()) {
                return Ok(Some(serde_json::from_value(
                    Value::Object(entry.clone())
                )?));
            }
        }

        Ok(None)
    }

    pub async fn save_metadata(&self, file_id: &str, entry: &CacheEntry) -> Result<()> {
        let cache_data = if self.metadata_file.exists() {
            let content = fs::read_to_string(&self.metadata_file).await?;
            serde_json::from_str(&content)?
        } else {
            serde_json::json!({})
        };

        let mut caches = cache_data
            .get("caches")
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_else(|| serde_json::Map::new());

        let entry_json = serde_json::to_value(entry)?;
        caches.insert(file_id.to_string(), entry_json);

        let updated = serde_json::json!({"caches": caches});
        fs::write(&self.metadata_file, updated.to_string()).await?;

        info!("Saved metadata for file: {}", file_id);
        Ok(())
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct CacheEntry {
    pub file_id: String,
    pub timestamp: i64,
    pub size_bytes: u64,
    pub format: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_service_creation() {
        let config = crate::config::AppConfig {
            nextcloud_url: "http://localhost".to_string(),
            app_id: "test".to_string(),
            app_secret: "secret".to_string(),
            app_version: "0.1.0".to_string(),
            host: "0.0.0.0".to_string(),
            port: 8080,
            persistent_storage: "/tmp/test".to_string(),
            cache_duration_days: 30,
            conversion_max_size_gb: 10,
            sampling_method: crate::config::SamplingMethod::Poisson,
        };

        let service = CacheService::new(&config);
        assert_eq!(service.base_dir, PathBuf::from("/tmp/test"));
    }
}
