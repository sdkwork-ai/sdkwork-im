use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudSendMessageRequest {
    #[serde(rename = "messageType")]
    pub message_type: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payload: Option<std::collections::HashMap<String, serde_json::Value>>,

    #[serde(rename = "clientMsgId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_msg_id: Option<String>,

    #[serde(rename = "replyToMessageId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_message_id: Option<String>,

    #[serde(rename = "senderUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_user_id: Option<String>,

    #[serde(rename = "conversationId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,
}
