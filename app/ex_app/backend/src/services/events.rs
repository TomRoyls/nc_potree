use crate::config::AppConfig;
use crate::services::cache::CacheService;
use anyhow::Result;
use std::path::PathBuf;
use tokio::fs;
use tracing::info;

pub struct EventService;

impl EventService {
    pub async fn handle_node_deleted(
        config: &AppConfig,
        _cache: &CacheService,
        file_id: &str,
        _file_path: &str,
        _filename: &str,
    ) -> Result<()> {
        info!(
            "Processing node deleted event: file_id={}",
            file_id
        );

        let cache_dir = PathBuf::from(&config.persistent_storage);
        let pointcloud_dir = cache_dir.join("pointclouds").join(file_id);

        if pointcloud_dir.exists() {
            info!("Removing point cloud directory: {:?}", pointcloud_dir);
            fs::remove_dir_all(&pointcloud_dir).await?;
            info!("Point cloud directory removed successfully");
        }

        Ok(())
    }
}
