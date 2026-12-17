use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudMember {
    #[serde(rename = "conversationId")]
    pub conversation_id: String,

    #[serde(rename = "userId")]
    pub user_id: String,

    pub role: String,

    pub state: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nickname: Option<String>,

    #[serde(rename = "mutedUntil")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muted_until: Option<String>,

    #[serde(rename = "joinedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joined_at: Option<String>,
}
