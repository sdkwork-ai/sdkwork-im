use serde::{Deserialize, Serialize};

use crate::models::{DataMemberView, DataPageInfo};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataMemberListData {
    pub items: Vec<DataMemberView>,

    #[serde(rename = "pageInfo")]
    pub page_info: DataPageInfo,
}
