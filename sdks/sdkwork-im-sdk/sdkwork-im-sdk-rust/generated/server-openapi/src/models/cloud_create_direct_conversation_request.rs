use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudCreateDirectConversationRequest {
    #[serde(rename = "peerUserId")]
    pub peer_user_id: String,
}
