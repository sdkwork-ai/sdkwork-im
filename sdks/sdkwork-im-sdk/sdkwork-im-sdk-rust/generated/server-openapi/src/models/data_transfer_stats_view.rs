use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct DataTransferStatsView {
    #[serde(rename = "channelCount")]
    pub channel_count: String,

    #[serde(rename = "activeLinkCount")]
    pub active_link_count: String,

    #[serde(rename = "totalChannelsCreated")]
    pub total_channels_created: String,

    #[serde(rename = "totalChannelsDeleted")]
    pub total_channels_deleted: String,

    #[serde(rename = "totalMessagesPublished")]
    pub total_messages_published: String,

    #[serde(rename = "totalMessageBytes")]
    pub total_message_bytes: String,

    #[serde(rename = "totalDeliveries")]
    pub total_deliveries: String,

    #[serde(rename = "totalRealtimeDropped")]
    pub total_realtime_dropped: String,

    #[serde(rename = "totalBackpressureDropped")]
    pub total_backpressure_dropped: String,

    #[serde(rename = "totalRateLimited")]
    pub total_rate_limited: String,

    #[serde(rename = "totalDuplicates")]
    pub total_duplicates: String,

    #[serde(rename = "totalTrimmedMessages")]
    pub total_trimmed_messages: String,

    #[serde(rename = "pendingMessages")]
    pub pending_messages: String,
}
