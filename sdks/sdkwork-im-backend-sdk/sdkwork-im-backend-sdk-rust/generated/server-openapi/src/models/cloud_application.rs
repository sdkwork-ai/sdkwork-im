use serde::{Deserialize, Serialize};

use crate::models::{CloudEnvironment};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudApplication {
    #[serde(rename = "applicationId")]
    pub application_id: String,

    #[serde(rename = "appKey")]
    pub app_key: String,

    pub name: String,

    pub description: String,

    #[serde(rename = "iconUrl")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,

    #[serde(rename = "appType")]
    pub app_type: String,

    pub status: String,

    pub environments: Vec<CloudEnvironment>,

    #[serde(rename = "createdBy")]
    pub created_by: String,

    #[serde(rename = "createdAt")]
    pub created_at: String,

    #[serde(rename = "updatedAt")]
    pub updated_at: String,

    #[serde(rename = "disabledAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_at: Option<String>,
}
