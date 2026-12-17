use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudAddMembersRequest {
    #[serde(rename = "userIds")]
    pub user_ids: Vec<String>,
}
