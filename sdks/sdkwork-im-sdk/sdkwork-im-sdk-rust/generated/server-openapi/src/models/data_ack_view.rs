use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataAckView {
    #[serde(rename = "channelId")]
    pub channel_id: String,

    #[serde(rename = "ackedSeq")]
    pub acked_seq: String,

    #[serde(rename = "trimmedThroughSeq")]
    pub trimmed_through_seq: String,
}
