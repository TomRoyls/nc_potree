use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthStatus {
    pub status: String,
}

impl Default for HealthStatus {
    fn default() -> Self {
        Self {
            status: "ok".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InitResponse {
    pub status: String,
    pub message: Option<String>,
    pub app_info: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EnabledResponse {
    pub status: String,
    pub message: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CacheMetadata {
    pub file_id: String,
    pub timestamp: i64,
    pub size_bytes: u64,
    pub point_count: Option<u64>,
    pub format: String,
    pub conversion_status: ConversionStatus,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ConversionStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "converting")]
    Converting,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConversionRequest {
    pub file_id: String,
    pub name: String,
    pub directory: String,
    pub etag: String,
    pub mime: String,
    pub file_type: String,
    pub size: u64,
    pub user_id: String,
    pub instance_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeDeletedEvent {
    pub event_type: String,
    pub event_subtype: String,
    pub event_data: NodeEventData,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeEventData {
    pub target: NodeTarget,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeTarget {
    pub fileid: String,
    pub path: String,
}
