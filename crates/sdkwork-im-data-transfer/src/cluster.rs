//! Cross-node replication contract for data channels.
//!
//! Session gateway nodes exchange these events over the signed cluster bus so
//! channel metadata, memberships, published frames, and acknowledgement cursors
//! converge across replicas without requiring player-to-gateway affinity.

use serde::{Deserialize, Serialize};

use crate::model::{DataChannel, DataMember, DataMessage};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DataTransferClusterEvent {
    ChannelUpsert {
        origin_node_id: String,
        channel: DataChannel,
    },
    ChannelDelete {
        origin_node_id: String,
        channel_id: String,
    },
    MemberUpsert {
        origin_node_id: String,
        channel_id: String,
        member: DataMember,
    },
    MemberDelete {
        origin_node_id: String,
        channel_id: String,
        principal_id: String,
    },
    Message {
        origin_node_id: String,
        message: DataMessage,
    },
    Ack {
        origin_node_id: String,
        channel_id: String,
        principal_id: String,
        acked_seq: u64,
    },
}

impl DataTransferClusterEvent {
    pub fn origin_node_id(&self) -> &str {
        match self {
            Self::ChannelUpsert { origin_node_id, .. }
            | Self::ChannelDelete { origin_node_id, .. }
            | Self::MemberUpsert { origin_node_id, .. }
            | Self::MemberDelete { origin_node_id, .. }
            | Self::Message { origin_node_id, .. }
            | Self::Ack { origin_node_id, .. } => origin_node_id.as_str(),
        }
    }
}

/// Transport boundary implemented by the session gateway over the existing
/// signed Redis cluster bus. Tests can substitute an in-memory fanout hub.
pub trait DataTransferClusterTransport: Send + Sync {
    fn publish_event(&self, event: DataTransferClusterEvent) -> Result<(), String>;
}
