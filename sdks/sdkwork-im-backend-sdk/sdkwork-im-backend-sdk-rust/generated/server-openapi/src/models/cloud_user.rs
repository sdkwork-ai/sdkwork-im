use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudUser {
    #[serde(rename = "userId")]
    pub user_id: String,

    pub nickname: String,

    #[serde(rename = "avatarUrl")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,

    pub gender: String,

    pub profile: std::collections::HashMap<String, serde_json::Value>,

    #[serde(rename = "customFields")]
    pub custom_fields: std::collections::HashMap<String, serde_json::Value>,

    pub tags: Vec<String>,

    pub status: String,

    #[serde(rename = "platformUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platform_user_id: Option<String>,

    #[serde(rename = "createdAt")]
    pub created_at: String,

    #[serde(rename = "updatedAt")]
    pub updated_at: String,

    #[serde(rename = "lastActiveAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_active_at: Option<String>,

    #[serde(rename = "deactivatedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deactivated_at: Option<String>,
}
