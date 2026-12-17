use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudConversation {
    #[serde(rename = "conversationId")]
    pub conversation_id: String,

    #[serde(rename = "conversationType")]
    pub conversation_type: String,

    pub name: String,

    #[serde(rename = "avatarUrl")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,

    pub announcement: String,

    #[serde(rename = "ownerUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<String>,

    #[serde(rename = "memberCount")]
    pub member_count: String,

    #[serde(rename = "maxMembers")]
    pub max_members: String,

    pub status: String,

    #[serde(rename = "peerUserId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer_user_id: Option<String>,

    #[serde(rename = "lastMessageId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_message_id: Option<String>,

    #[serde(rename = "lastMessageSeq")]
    pub last_message_seq: String,

    #[serde(rename = "lastMessageAt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_message_at: Option<String>,

    #[serde(rename = "lastMessageSummary")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_message_summary: Option<String>,

    #[serde(rename = "unreadCount")]
    pub unread_count: String,

    pub pinned: bool,

    pub muted: bool,

    #[serde(rename = "createdAt")]
    pub created_at: String,

    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}
