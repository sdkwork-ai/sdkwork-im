use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudToken {
    #[serde(rename = "userId")]
    pub user_id: String,

    #[serde(rename = "sessionId")]
    pub session_id: String,

    #[serde(rename = "deviceId")]
    pub device_id: String,

    pub token: String,

    #[serde(rename = "expiresAt")]
    pub expires_at: String,
}
