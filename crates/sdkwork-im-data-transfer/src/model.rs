use std::collections::BTreeMap;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{DataTransferError, DataTransferResult};

/// Delivery tier for a data channel.
///
/// - `Realtime`: low-latency best-effort delivery. Datagram transports such as
///   UDP are preferred; slow consumers drop frames instead of stalling the fanout.
/// - `Standard`: ordered reliable delivery with retention and acknowledgement so
///   clients can catch up after a disconnect.
/// - `Bulk`: low-priority, flow-controlled store-and-forward traffic for large
///   payloads that must never starve realtime game state updates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataDeliveryTier {
    Realtime,
    Standard,
    Bulk,
}

impl DataDeliveryTier {
    pub const ALL: [Self; 3] = [Self::Realtime, Self::Standard, Self::Bulk];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Realtime => "realtime",
            Self::Standard => "standard",
            Self::Bulk => "bulk",
        }
    }

    pub fn parse(value: &str) -> DataTransferResult<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "realtime" | "real_time" | "realtime_high" => Ok(Self::Realtime),
            "standard" | "reliable" | "low_latency" => Ok(Self::Standard),
            "bulk" | "batch" | "deferred" => Ok(Self::Bulk),
            other => Err(DataTransferError::InvalidRequest(format!(
                "unsupported delivery class: {other}"
            ))),
        }
    }

    pub const fn requires_acknowledgement(self) -> bool {
        matches!(self, Self::Standard | Self::Bulk)
    }

    pub const fn is_realtime(self) -> bool {
        matches!(self, Self::Realtime)
    }

    pub const fn default_protocol(self) -> DataTransportProtocol {
        match self {
            Self::Realtime => DataTransportProtocol::Udp,
            Self::Standard => DataTransportProtocol::Tcp,
            Self::Bulk => DataTransportProtocol::Tcp,
        }
    }

    pub const fn priority_rank(self) -> u8 {
        match self {
            Self::Realtime => 0,
            Self::Standard => 1,
            Self::Bulk => 2,
        }
    }

    pub fn default_protocols(self) -> Vec<DataTransportProtocol> {
        match self {
            Self::Realtime => vec![
                DataTransportProtocol::Udp,
                DataTransportProtocol::Tcp,
                DataTransportProtocol::Quic,
                DataTransportProtocol::WebSocket,
            ],
            Self::Standard | Self::Bulk => DataTransportProtocol::ALL.to_vec(),
        }
    }
}

impl FromStr for DataDeliveryTier {
    type Err = DataTransferError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

/// Transport protocol selected for a data channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataTransportProtocol {
    Udp,
    Tcp,
    Quic,
    WebSocket,
    Http,
}

impl DataTransportProtocol {
    pub const ALL: [Self; 5] = [
        Self::Udp,
        Self::Tcp,
        Self::Quic,
        Self::WebSocket,
        Self::Http,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Udp => "udp",
            Self::Tcp => "tcp",
            Self::Quic => "quic",
            Self::WebSocket => "websocket",
            Self::Http => "http",
        }
    }

    pub fn parse(value: &str) -> DataTransferResult<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "udp" => Ok(Self::Udp),
            "tcp" => Ok(Self::Tcp),
            "quic" => Ok(Self::Quic),
            "ws" | "websocket" | "web_socket" => Ok(Self::WebSocket),
            "http" | "https" | "long_poll" => Ok(Self::Http),
            other => Err(DataTransferError::InvalidRequest(format!(
                "unsupported data transport protocol: {other}"
            ))),
        }
    }

    pub const fn is_datagram(self) -> bool {
        matches!(self, Self::Udp)
    }

    pub const fn is_stream(self) -> bool {
        matches!(self, Self::Tcp | Self::Quic | Self::WebSocket)
    }

    pub const fn supports_ordered_delivery(self) -> bool {
        matches!(self, Self::Tcp | Self::Quic | Self::WebSocket)
    }

    /// Reject protocol/tier combinations that would silently break the tier
    /// contract (for example requesting a best-effort UDP realtime stream over
    /// the request/response HTTP pull path).
    pub fn validate_for_tier(
        self,
        tier: DataDeliveryTier,
    ) -> DataTransferResult<()> {
        match (tier, self) {
            (DataDeliveryTier::Realtime, Self::Http) => Err(DataTransferError::InvalidRequest(
                "realtime delivery class cannot use the HTTP pull protocol".into(),
            )),
            (DataDeliveryTier::Realtime, Self::Tcp | Self::WebSocket | Self::Quic)
            | (DataDeliveryTier::Standard, Self::Udp) => {
                // Reliable tiers on UDP are accepted only as a hint; the
                // runtime still applies acknowledgement and retention, and
                // transports negotiate a reliable fallback when available.
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataChannelMode {
    Direct,
    Group,
    Broadcast,
}

impl DataChannelMode {
    pub fn parse(value: &str) -> DataTransferResult<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "direct" | "p2p" | "one_to_one" => Ok(Self::Direct),
            "group" | "channel" | "many_to_many" => Ok(Self::Group),
            "broadcast" | "fanout" | "one_to_many" => Ok(Self::Broadcast),
            other => Err(DataTransferError::InvalidRequest(format!(
                "unsupported data channel mode: {other}"
            ))),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Group => "group",
            Self::Broadcast => "broadcast",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataMemberRole {
    Owner,
    Publisher,
    Member,
    Subscriber,
}

impl DataMemberRole {
    pub fn parse(value: &str) -> DataTransferResult<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "owner" => Ok(Self::Owner),
            "publisher" | "presenter" | "admin" => Ok(Self::Publisher),
            "member" | "participant" => Ok(Self::Member),
            "subscriber" | "reader" | "viewer" => Ok(Self::Subscriber),
            other => Err(DataTransferError::InvalidRequest(format!(
                "unsupported data member role: {other}"
            ))),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Publisher => "publisher",
            Self::Member => "member",
            Self::Subscriber => "subscriber",
        }
    }

    pub const fn can_manage_channel(self) -> bool {
        matches!(self, Self::Owner)
    }

    pub const fn can_manage_members(self) -> bool {
        matches!(self, Self::Owner | Self::Publisher)
    }

    pub const fn can_publish(self, mode: DataChannelMode) -> bool {
        match mode {
            DataChannelMode::Broadcast => matches!(self, Self::Owner | Self::Publisher),
            DataChannelMode::Direct | DataChannelMode::Group => {
                matches!(self, Self::Owner | Self::Publisher | Self::Member)
            }
        }
    }
}

/// Verified caller identity projected into the data transfer runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataCaller {
    pub tenant_id: String,
    pub organization_id: String,
    pub principal_id: String,
    pub principal_kind: String,
    pub device_id: Option<String>,
    pub session_id: Option<String>,
}

impl DataCaller {
    pub fn new(
        tenant_id: impl Into<String>,
        organization_id: impl Into<String>,
        principal_id: impl Into<String>,
        principal_kind: impl Into<String>,
    ) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            organization_id: normalize_organization_id(organization_id.into().as_str()),
            principal_id: principal_id.into(),
            principal_kind: principal_kind.into(),
            device_id: None,
            session_id: None,
        }
    }

    pub fn with_device(mut self, device_id: impl Into<String>) -> Self {
        self.device_id = Some(device_id.into());
        self
    }

    pub fn with_session(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }
}

pub fn normalize_organization_id(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed == "0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataChannel {
    pub channel_id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub name: Option<String>,
    pub mode: DataChannelMode,
    pub delivery_class: DataDeliveryTier,
    pub allowed_protocols: Vec<DataTransportProtocol>,
    pub max_members: usize,
    pub max_payload_bytes: usize,
    pub ttl_ms: u64,
    pub max_retained_messages: usize,
    pub created_by: String,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
    pub direct_key: Option<String>,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataMember {
    pub channel_id: String,
    pub principal_id: String,
    pub principal_kind: String,
    pub role: DataMemberRole,
    pub joined_at_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataMessage {
    pub message_id: String,
    pub channel_id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub seq: u64,
    pub sender_principal_id: String,
    pub sender_principal_kind: String,
    pub sender_device_id: Option<String>,
    pub client_message_id: Option<String>,
    pub delivery_class: DataDeliveryTier,
    pub protocol: DataTransportProtocol,
    pub priority: u8,
    pub content_type: String,
    pub payload: Vec<u8>,
    pub created_at_ms: u64,
    pub expires_at_ms: Option<u64>,
    pub checksum: u64,
}

impl DataMessage {
    pub fn logical_size(&self) -> usize {
        self.payload.len() + 256
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateChannelRequest {
    pub name: Option<String>,
    pub mode: DataChannelMode,
    pub delivery_class: Option<DataDeliveryTier>,
    pub allowed_protocols: Option<Vec<DataTransportProtocol>>,
    pub direct_peer_principal_id: Option<String>,
    pub direct_peer_principal_kind: Option<String>,
    pub max_members: Option<usize>,
    pub max_payload_bytes: Option<usize>,
    pub ttl_ms: Option<u64>,
    pub max_retained_messages: Option<usize>,
    pub metadata: BTreeMap<String, String>,
}

impl Default for CreateChannelRequest {
    fn default() -> Self {
        Self {
            name: None,
            mode: DataChannelMode::Group,
            delivery_class: None,
            allowed_protocols: None,
            direct_peer_principal_id: None,
            direct_peer_principal_kind: None,
            max_members: None,
            max_payload_bytes: None,
            ttl_ms: None,
            max_retained_messages: None,
            metadata: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateChannelOutcome {
    pub channel: DataChannel,
    pub created: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateChannelRequest {
    pub name: Option<String>,
    pub delivery_class: Option<DataDeliveryTier>,
    pub allowed_protocols: Option<Vec<DataTransportProtocol>>,
    pub ttl_ms: Option<u64>,
    pub max_retained_messages: Option<usize>,
    pub metadata: Option<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishRequest {
    pub client_message_id: Option<String>,
    pub delivery_class: Option<DataDeliveryTier>,
    pub protocol: Option<DataTransportProtocol>,
    pub priority: Option<u8>,
    pub content_type: Option<String>,
    pub payload: Vec<u8>,
    pub ttl_ms: Option<u64>,
    pub exclude_device_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishOutcome {
    pub message: DataMessage,
    pub duplicate: bool,
    pub delivered_links: usize,
    pub dropped_links: usize,
    pub trimmed_messages: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullOutcome {
    pub channel_id: String,
    pub items: Vec<DataMessage>,
    pub next_after_seq: u64,
    pub has_more: bool,
    pub trimmed_through_seq: u64,
    pub acked_seq: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListChannelsOutcome {
    pub items: Vec<DataChannel>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListMembersOutcome {
    pub items: Vec<ChannelMemberView>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelMemberView {
    pub channel_id: String,
    pub principal_id: String,
    pub principal_kind: String,
    pub role: DataMemberRole,
    pub joined_at_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelSubscriptionView {
    pub channel_id: String,
    pub mode: DataChannelMode,
    pub delivery_class: DataDeliveryTier,
    pub allowed_protocols: Vec<DataTransportProtocol>,
    pub latest_seq: u64,
    pub acked_seq: u64,
    pub pending_count: u64,
}

/// Frame delivered to a connected link or returned from a pull request.
#[derive(Clone, Debug)]
pub struct DataDelivery {
    pub message: std::sync::Arc<DataMessage>,
    pub channel_mode: DataChannelMode,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataTransferStats {
    pub channel_count: u64,
    pub active_link_count: u64,
    pub total_channels_created: u64,
    pub total_channels_deleted: u64,
    pub total_messages_published: u64,
    pub total_message_bytes: u64,
    pub total_deliveries: u64,
    pub total_realtime_dropped: u64,
    pub total_backpressure_dropped: u64,
    pub total_rate_limited: u64,
    pub total_duplicates: u64,
    pub total_trimmed_messages: u64,
    pub pending_messages: u64,
}
