use std::path::{Path, PathBuf};

/// Path utilities for persistent storage and cache management
pub struct Paths {
    pub persistent_storage: PathBuf,
    pub pointclouds_dir: PathBuf,
    pub cache_metadata_file: PathBuf,
}

impl Paths {
    /// Initialize paths from environment or defaults
    pub fn new(storage_path: &str) -> Self {
        let persistent_storage = PathBuf::from(storage_path);
        let pointclouds_dir = persistent_storage.join("pointclouds");
        let cache_metadata_file = persistent_storage.join("cache_metadata.json");

        Self {
            persistent_storage,
            pointclouds_dir,
            cache_metadata_file,
        }
    }

    /// Initialize paths from environment or defaults
    pub fn from_persistent_storage(storage_path: &str) -> Self {
        Self::new(storage_path)
    }

    /// Get cache directory for a specific file ID
    pub fn get_cache_dir(&self, file_id: &str) -> PathBuf {
        self.pointclouds_dir.join(file_id)
    }

    /// Check if cache exists for a file
    pub fn cache_exists(&self, file_id: &str) -> bool {
        self.get_cache_dir(file_id).exists()
    }

    /// Potree output files
    pub fn potree_cloud_js(&self, file_id: &str) -> PathBuf {
        self.get_cache_dir(file_id).join("cloud.js")
    }

    pub fn potree_data_dir(&self, file_id: &str) -> PathBuf {
        self.get_cache_dir(file_id).join("data")
    }

    /// Get pointcloud path for a specific file ID
    pub fn get_pointcloud_path(&self, file_id: &str) -> PathBuf {
        self.get_cache_dir(file_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paths_initialization() {
        let paths = Paths::from_persistent_storage("/nc_app_test");
        assert_eq!(paths.persistent_storage, PathBuf::from("/nc_app_test"));
        assert_eq!(
            paths.pointclouds_dir,
            PathBuf::from("/nc_app_test/pointclouds")
        );
    }

    #[test]
    fn test_cache_dir() {
        let paths = Paths::from_persistent_storage("/storage");
        let cache_dir = paths.get_cache_dir("12345");
        assert_eq!(cache_dir, PathBuf::from("/storage/pointclouds/12345"));
    }
}
