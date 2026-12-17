use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudTransferOwnerRequest {
    #[serde(rename = "newOwnerUserId")]
    pub new_owner_user_id: String,
}
