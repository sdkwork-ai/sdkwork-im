use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudMarkReadRequest {
    #[serde(rename = "readSeq")]
    pub read_seq: String,
}
