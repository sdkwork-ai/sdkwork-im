use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudMessage {
    #[serde(rename = "conversationId")]
    pub conversation_id: String,

    #[serde(rename = "messageId")]
    pub message_id: String,

    #[serde(rename = "messageSeq")]
    pub message_seq: String,

    #[serde(rename = "senderKind")]
    pub sender_kind: String,

    #[serde(rename = "senderUserId")]
    pub sender_user_id: String,

    #[serde(rename = "clientMsgId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_msg_id: Option<String>,

    #[serde(rename = "messageType")]
    pub message_type: String,

    pub payload: std::collections::HashMap<String, serde_json::Value>,

    #[serde(rename = "replyToMessageId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_message_id: Option<String>,

    pub status: String,

    #[serde(rename = "createdAt")]
    pub created_at: String,

    #[serde(rename = "updatedAt")]
    pub updated_at: String,

    #[serde(rename = "editedAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<String>,

    #[serde(rename = "recalledAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recalled_at: Option<String>,
}
