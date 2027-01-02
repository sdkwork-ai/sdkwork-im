use serde::{Deserialize, Serialize};

use crate::models::{DataMessageView};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataPublishResultView {
    pub duplicate: bool,

    #[serde(rename = "deliveredLinks")]
    pub delivered_links: String,

    #[serde(rename = "droppedLinks")]
    pub dropped_links: String,

    pub message: DataMessageView,
}
