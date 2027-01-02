use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct AckDataMessagesRequest {
    #[serde(rename = "ackedSeq")]
    pub acked_seq: String,
}
