use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudConversationPreferences {
    #[serde(rename = "conversationId")]
    pub conversation_id: String,

    pub pinned: bool,

    pub muted: bool,

    pub hidden: bool,
}
