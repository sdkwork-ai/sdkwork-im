use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudIssueTokenRequest {
    #[serde(rename = "deviceId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,

    #[serde(rename = "deviceName")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_name: Option<String>,

    #[serde(rename = "deviceType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,

    #[serde(rename = "osVersion")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,

    #[serde(rename = "clientVersion")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_version: Option<String>,

    #[serde(rename = "expiresInSeconds")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_seconds: Option<String>,
}
