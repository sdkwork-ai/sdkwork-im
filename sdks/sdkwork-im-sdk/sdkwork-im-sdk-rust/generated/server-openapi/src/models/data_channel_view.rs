use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataChannelView {
    #[serde(rename = "channelId")]
    pub channel_id: String,

    #[serde(rename = "tenantId")]
    pub tenant_id: String,

    #[serde(rename = "organizationId")]
    pub organization_id: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    pub mode: String,

    #[serde(rename = "deliveryClass")]
    pub delivery_class: String,

    #[serde(rename = "allowedProtocols")]
    pub allowed_protocols: Vec<String>,

    #[serde(rename = "maxMembers")]
    pub max_members: i64,

    #[serde(rename = "maxPayloadBytes")]
    pub max_payload_bytes: String,

    #[serde(rename = "ttlMs")]
    pub ttl_ms: String,

    #[serde(rename = "maxRetainedMessages")]
    pub max_retained_messages: i64,

    #[serde(rename = "createdBy")]
    pub created_by: String,

    #[serde(rename = "createdAtMs")]
    pub created_at_ms: String,

    #[serde(rename = "updatedAtMs")]
    pub updated_at_ms: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, String>>,
}
