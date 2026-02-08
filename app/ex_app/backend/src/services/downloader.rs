use crate::config::AppConfig;
use reqwest::Client;
use anyhow::Result;
use std::time::Duration;
use std::path::PathBuf;
use tracing::info;

pub struct DownloadedFile {
    pub path: PathBuf,
    pub size: u64,
}

pub struct WebDAVDownloader {
    base_url: String,
    app_id: String,
    app_secret: String,
}

impl WebDAVDownloader {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            base_url: config.nextcloud_url.clone(),
            app_id: config.app_id.clone(),
            app_secret: config.app_secret.clone(),
        }
    }

    pub async fn download_file(&self, file_id: &str, file_name: &str) -> Result<DownloadedFile> {
        let webdav_url = format!("{}/remote.php/webdav.php/files/{}", self.base_url, file_id);

        info!("Downloading file from WebDAV: {}", webdav_url);

        let client = Client::builder()
            .timeout(Duration::from_secs(600))
            .build()?;

        let response = client
            .get(&webdav_url)
            .basic_auth(&self.app_id, Some(&self.app_secret))
            .send()
            .await?;

        let path = PathBuf::from("/tmp").join(file_name);
        let bytes = response.bytes().await?;

        tokio::fs::write(&path, bytes.as_ref()).await?;

        info!("Downloaded file to: {:?}", path);

        Ok(DownloadedFile {
            path,
            size: bytes.len() as u64,
        })
    }
}
