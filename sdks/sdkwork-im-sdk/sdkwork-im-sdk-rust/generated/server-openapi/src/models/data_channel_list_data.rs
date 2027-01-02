use serde::{Deserialize, Serialize};

use crate::models::{DataChannelView, DataPageInfo};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataChannelListData {
    pub items: Vec<DataChannelView>,

    #[serde(rename = "pageInfo")]
    pub page_info: DataPageInfo,
}
