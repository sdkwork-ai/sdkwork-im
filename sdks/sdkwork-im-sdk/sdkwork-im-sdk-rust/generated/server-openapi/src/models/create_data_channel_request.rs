use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CreateDataChannelRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,

    #[serde(rename = "deliveryClass")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_class: Option<String>,

    #[serde(rename = "allowedProtocols")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_protocols: Option<Vec<String>>,

    #[serde(rename = "directPeerPrincipalId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_peer_principal_id: Option<String>,

    #[serde(rename = "directPeerPrincipalKind")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_peer_principal_kind: Option<String>,

    #[serde(rename = "maxMembers")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_members: Option<i64>,

    #[serde(rename = "maxPayloadBytes")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_payload_bytes: Option<String>,

    #[serde(rename = "ttlMs")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_ms: Option<String>,

    #[serde(rename = "maxRetainedMessages")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_retained_messages: Option<i64>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<std::collections::HashMap<String, String>>,
}
