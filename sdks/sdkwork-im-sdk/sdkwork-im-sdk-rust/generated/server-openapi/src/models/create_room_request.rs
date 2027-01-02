use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CreateRoomRequest {
    /// Optional canonical room conversation id; when omitted the server derives one.
    #[serde(rename = "conversationId")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conversation_id: Option<String>,

    #[serde(rename = "roomId")]
    pub room_id: String,

    #[serde(rename = "roomKind")]
    pub room_kind: String,

    /// Optional capacity override bounded by the room kind default (game 8, chat 1000, live 10000).
    #[serde(rename = "maxMembers")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_members: Option<i64>,
}
