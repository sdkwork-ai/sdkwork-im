use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudCredential {
    #[serde(rename = "credentialId")]
    pub credential_id: String,

    #[serde(rename = "applicationId")]
    pub application_id: String,

    pub environment: String,

    pub kind: String,

    pub name: String,

    #[serde(rename = "secretPrefix")]
    pub secret_prefix: String,

    pub scopes: Vec<String>,

    pub status: String,

    #[serde(rename = "createdBy")]
    pub created_by: String,

    #[serde(rename = "createdAt")]
    pub created_at: String,

    #[serde(rename = "lastUsedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<String>,

    #[serde(rename = "expiresAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,

    #[serde(rename = "revokedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<String>,
}
