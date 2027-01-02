use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct UpdateRoomRequest {
    /// New room capacity bounded by the room kind default and not below the active member count.
    #[serde(rename = "maxMembers")]
    pub max_members: i64,
}
