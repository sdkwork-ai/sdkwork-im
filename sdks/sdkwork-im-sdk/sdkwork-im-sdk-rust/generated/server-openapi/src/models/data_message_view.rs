use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataMessageView {
    #[serde(rename = "messageId")]
    pub message_id: String,

    #[serde(rename = "channelId")]
    pub channel_id: String,

    pub seq: String,

    #[serde(rename = "senderPrincipalId")]
    pub sender_principal_id: String,

    #[serde(rename = "senderPrincipalKind")]
    pub sender_principal_kind: String,

    #[serde(rename = "senderDeviceId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_device_id: Option<String>,

    #[serde(rename = "clientMessageId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_message_id: Option<String>,

    #[serde(rename = "deliveryClass")]
    pub delivery_class: String,

    pub protocol: String,

    pub priority: i64,

    #[serde(rename = "contentType")]
    pub content_type: String,

    /// Base64-encoded binary payload.
    pub payload: String,

    #[serde(rename = "payloadBytes")]
    pub payload_bytes: String,

    #[serde(rename = "createdAtMs")]
    pub created_at_ms: String,

    #[serde(rename = "expiresAtMs")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_ms: Option<String>,

    pub checksum: String,
}
