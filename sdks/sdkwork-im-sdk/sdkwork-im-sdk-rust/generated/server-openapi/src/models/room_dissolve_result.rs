use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct RoomDissolveResult {
    #[serde(rename = "roomId")]
    pub room_id: String,

    #[serde(rename = "conversationId")]
    pub conversation_id: String,

    pub accepted: bool,

    pub status: String,

    #[serde(rename = "eventId")]
    pub event_id: String,

    #[serde(rename = "archivedAt")]
    pub archived_at: String,
}
