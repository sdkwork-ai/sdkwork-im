use serde::{Deserialize, Serialize};

use crate::models::{DataMessageView, DataPageInfo};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataMessageListData {
    #[serde(rename = "channelId")]
    pub channel_id: String,

    pub items: Vec<DataMessageView>,

    #[serde(rename = "pageInfo")]
    pub page_info: DataPageInfo,

    #[serde(rename = "trimmedThroughSeq")]
    pub trimmed_through_seq: String,

    #[serde(rename = "ackedSeq")]
    pub acked_seq: String,
}
