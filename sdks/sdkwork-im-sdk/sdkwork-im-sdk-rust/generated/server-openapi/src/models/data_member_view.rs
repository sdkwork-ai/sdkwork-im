use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataMemberView {
    #[serde(rename = "channelId")]
    pub channel_id: String,

    #[serde(rename = "principalId")]
    pub principal_id: String,

    #[serde(rename = "principalKind")]
    pub principal_kind: String,

    pub role: String,

    #[serde(rename = "joinedAtMs")]
    pub joined_at_ms: String,
}
