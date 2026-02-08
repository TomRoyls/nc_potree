use crate::config::AppConfig;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use anyhow::Result;
use std::time::Duration;
use tracing::{info, error};

#[derive(Debug, Serialize)]
pub struct OcsApiRequest<T> {
    ocs: OcsData<T>,
}

#[derive(Debug, Serialize)]
struct OcsData<T> {
    #[serde(rename = "meta")]
    meta: OcsMeta,
    data: T,
}

#[derive(Debug, Serialize, Deserialize)]
struct OcsMeta {
    status: String,
    statuscode: u16,
    message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileActionRegistration {
    pub name: String,
    #[serde(rename = "displayName")]
    pub display_name: String,
    #[serde(rename = "mime")]
    pub mime: Option<String>,
    pub extension: Option<Vec<String>>,
    pub permissions: u32,
    pub order: i32,
    pub icon: String,
    #[serde(rename = "actionHandler")]
    pub action_handler: String,
}

pub struct OcsClient {
    base_url: String,
    app_id: String,
    app_secret: String,
}

impl OcsClient {
    pub fn new(config: &AppConfig) -> Self {
        Self {
            base_url: config.nextcloud_url.clone(),
            app_id: config.app_id.clone(),
            app_secret: config.app_secret.clone(),
        }
    }

    pub async fn register_file_action(&self, action: &FileActionRegistration) -> Result<()> {
        let url = format!("{}/ocs/v2.php/apps/files/api/v1/actions", self.base_url);

        info!("Registering file action: {}", url);

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?;

        let ocs_request = OcsApiRequest {
            ocs: OcsData {
                meta: OcsMeta {
                    status: "ok".to_string(),
                    statuscode: 100,
                    message: "OK".to_string(),
                },
                data: action,
            },
        };

        let response = client
            .post(&url)
            .basic_auth(&self.app_id, Some(&self.app_secret))
            .json(&ocs_request)
            .send()
            .await
            .map_err(|e| anyhow::anyhow!("Failed to register file action: {}", e))?;

        if response.status().is_success() {
            info!("File action registration successful");
            Ok(())
        } else {
            let status = response.status();
            error!("File action registration failed with status: {}", status);
            Err(anyhow::anyhow!("File action registration failed with HTTP status: {}", status))
        }
    }
}
