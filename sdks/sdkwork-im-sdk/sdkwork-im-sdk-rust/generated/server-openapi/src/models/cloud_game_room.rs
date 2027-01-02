use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudGameRoom {
    #[serde(rename = "roomId")]
    pub room_id: String,

    #[serde(rename = "conversationId")]
    pub conversation_id: String,

    #[serde(rename = "gameId")]
    pub game_id: String,

    pub name: String,

    #[serde(rename = "ownerUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<String>,

    pub status: String,

    #[serde(rename = "memberCount")]
    pub member_count: String,

    #[serde(rename = "maxMembers")]
    pub max_members: String,

    pub metadata: std::collections::HashMap<String, serde_json::Value>,

    #[serde(rename = "createdAt")]
    pub created_at: String,

    #[serde(rename = "updatedAt")]
    pub updated_at: String,

    #[serde(rename = "dissolvedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dissolved_at: Option<String>,
}
