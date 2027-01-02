use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PublishDataMessageRequest {
    #[serde(rename = "clientMessageId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_message_id: Option<String>,

    #[serde(rename = "deliveryClass")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_class: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<i64>,

    #[serde(rename = "contentType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,

    /// Base64-encoded binary payload.
    pub payload: String,

    #[serde(rename = "ttlMs")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_ms: Option<String>,

    #[serde(rename = "excludeDeviceId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclude_device_id: Option<String>,
}
