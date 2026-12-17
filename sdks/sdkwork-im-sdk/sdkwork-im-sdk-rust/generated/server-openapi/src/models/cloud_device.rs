use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudDevice {
    #[serde(rename = "deviceId")]
    pub device_id: String,

    #[serde(rename = "userId")]
    pub user_id: String,

    #[serde(rename = "deviceName")]
    pub device_name: String,

    #[serde(rename = "deviceType")]
    pub device_type: String,

    #[serde(rename = "osVersion")]
    pub os_version: String,

    #[serde(rename = "clientVersion")]
    pub client_version: String,

    pub status: String,

    #[serde(rename = "createdAt")]
    pub created_at: String,

    #[serde(rename = "lastActiveAt")]
    pub last_active_at: String,

    #[serde(rename = "revokedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<String>,
}
