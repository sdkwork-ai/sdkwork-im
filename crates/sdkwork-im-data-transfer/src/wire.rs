use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sdkwork_utils_rust::{base64_decode, base64_encode};

use crate::error::{DataTransferError, DataTransferResult};
use crate::fragment::payload_checksum;
use crate::model::{
    ChannelMemberView, ChannelSubscriptionView, CreateChannelRequest, DataChannel, DataDelivery,
    DataDeliveryTier, DataMemberRole, DataMessage, DataTransportProtocol, PullOutcome,
    PublishRequest, UpdateChannelRequest,
};

pub const CCP_DATA_SUBSCRIBE_SCHEMA: &str = "cc.data.subscribe.v1";
pub const CCP_DATA_SUBSCRIBED_SCHEMA: &str = "cc.data.subscribed.v1";
pub const CCP_DATA_PUBLISH_SCHEMA: &str = "cc.data.publish.v1";
pub const CCP_DATA_PUBLISH_CHUNK_SCHEMA: &str = "cc.data.publish.chunk.v1";
pub const CCP_DATA_PUBLISH_CHUNK_ACK_SCHEMA: &str = "cc.data.publish.chunk_ack.v1";
pub const CCP_DATA_PUBLISHED_SCHEMA: &str = "cc.data.published.v1";
pub const CCP_DATA_FRAME_SCHEMA: &str = "cc.data.frame.v1";
pub const CCP_DATA_FRAGMENT_SCHEMA: &str = "cc.data.fragment.v1";
pub const CCP_DATA_PULL_SCHEMA: &str = "cc.data.pull.v1";
pub const CCP_DATA_WINDOW_SCHEMA: &str = "cc.data.window.v1";
pub const CCP_DATA_ACK_SCHEMA: &str = "cc.data.ack.v1";
pub const CCP_DATA_ACKED_SCHEMA: &str = "cc.data.acked.v1";
pub const CCP_DATA_ERROR_SCHEMA: &str = "cc.data.error.v1";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataChannelView {
    pub channel_id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub name: Option<String>,
    pub mode: String,
    pub delivery_class: DataDeliveryTier,
    pub allowed_protocols: Vec<DataTransportProtocol>,
    pub max_members: u32,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub max_payload_bytes: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub ttl_ms: u64,
    pub max_retained_messages: u32,
    pub created_by: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub created_at_ms: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub updated_at_ms: u64,
    pub metadata: BTreeMap<String, String>,
}

impl DataChannelView {
    pub fn from_channel(channel: &DataChannel) -> Self {
        Self {
            channel_id: channel.channel_id.clone(),
            tenant_id: channel.tenant_id.clone(),
            organization_id: channel.organization_id.clone(),
            name: channel.name.clone(),
            mode: channel.mode.as_str().to_owned(),
            delivery_class: channel.delivery_class,
            allowed_protocols: channel.allowed_protocols.clone(),
            max_members: u32::try_from(channel.max_members).unwrap_or(u32::MAX),
            max_payload_bytes: channel.max_payload_bytes as u64,
            ttl_ms: channel.ttl_ms,
            max_retained_messages: u32::try_from(channel.max_retained_messages)
                .unwrap_or(u32::MAX),
            created_by: channel.created_by.clone(),
            created_at_ms: channel.created_at_ms,
            updated_at_ms: channel.updated_at_ms,
            metadata: channel.metadata.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataMemberView {
    pub channel_id: String,
    pub principal_id: String,
    pub principal_kind: String,
    pub role: DataMemberRole,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub joined_at_ms: u64,
}

impl From<ChannelMemberView> for DataMemberView {
    fn from(view: ChannelMemberView) -> Self {
        Self {
            channel_id: view.channel_id,
            principal_id: view.principal_id,
            principal_kind: view.principal_kind,
            role: view.role,
            joined_at_ms: view.joined_at_ms,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataMessageView {
    pub message_id: String,
    pub channel_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub seq: u64,
    pub sender_principal_id: String,
    pub sender_principal_kind: String,
    pub sender_device_id: Option<String>,
    pub client_message_id: Option<String>,
    pub delivery_class: DataDeliveryTier,
    pub protocol: DataTransportProtocol,
    pub priority: u8,
    pub content_type: String,
    pub payload: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub payload_bytes: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub created_at_ms: u64,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub expires_at_ms: Option<u64>,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub checksum: u64,
}

impl DataMessageView {
    pub fn from_message(message: &DataMessage) -> Self {
        Self {
            message_id: message.message_id.clone(),
            channel_id: message.channel_id.clone(),
            seq: message.seq,
            sender_principal_id: message.sender_principal_id.clone(),
            sender_principal_kind: message.sender_principal_kind.clone(),
            sender_device_id: message.sender_device_id.clone(),
            client_message_id: message.client_message_id.clone(),
            delivery_class: message.delivery_class,
            protocol: message.protocol,
            priority: message.priority,
            content_type: message.content_type.clone(),
            payload: base64_encode(message.payload.as_slice()),
            payload_bytes: message.payload.len() as u64,
            created_at_ms: message.created_at_ms,
            expires_at_ms: message.expires_at_ms,
            checksum: message.checksum,
        }
    }

    pub fn payload_bytes(&self) -> DataTransferResult<Vec<u8>> {
        base64_decode(self.payload.as_str()).ok_or_else(|| {
            DataTransferError::InvalidRequest("payload must be valid base64".into())
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelSubscriptionViewWire {
    pub channel_id: String,
    pub mode: String,
    pub delivery_class: DataDeliveryTier,
    pub allowed_protocols: Vec<DataTransportProtocol>,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub latest_seq: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub acked_seq: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub pending_count: u64,
}

impl From<ChannelSubscriptionView> for ChannelSubscriptionViewWire {
    fn from(view: ChannelSubscriptionView) -> Self {
        Self {
            channel_id: view.channel_id,
            mode: view.mode.as_str().to_owned(),
            delivery_class: view.delivery_class,
            allowed_protocols: view.allowed_protocols,
            latest_seq: view.latest_seq,
            acked_seq: view.acked_seq,
            pending_count: view.pending_count,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateChannelHttpRequest {
    pub name: Option<String>,
    pub mode: Option<String>,
    pub delivery_class: Option<String>,
    pub allowed_protocols: Option<Vec<String>>,
    pub direct_peer_principal_id: Option<String>,
    pub direct_peer_principal_kind: Option<String>,
    pub max_members: Option<u32>,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub max_payload_bytes: Option<u64>,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub ttl_ms: Option<u64>,
    pub max_retained_messages: Option<u32>,
    #[serde(default)]
    pub metadata: BTreeMap<String, String>,
}

impl CreateChannelHttpRequest {
    pub fn into_domain(self) -> DataTransferResult<CreateChannelRequest> {
        let mode = match self.mode.as_deref() {
            Some(value) => crate::model::DataChannelMode::parse(value)?,
            None => crate::model::DataChannelMode::Group,
        };
        let delivery_class = match self.delivery_class.as_deref() {
            Some(value) => Some(DataDeliveryTier::parse(value)?),
            None => None,
        };
        let allowed_protocols = match self.allowed_protocols {
            Some(values) => {
                let mut parsed = Vec::with_capacity(values.len());
                for value in values {
                    parsed.push(DataTransportProtocol::parse(value.as_str())?);
                }
                Some(parsed)
            }
            None => None,
        };
        Ok(CreateChannelRequest {
            name: self.name,
            mode,
            delivery_class,
            allowed_protocols,
            direct_peer_principal_id: self.direct_peer_principal_id,
            direct_peer_principal_kind: self.direct_peer_principal_kind,
            max_members: self
                .max_members
                .map(|value| usize::try_from(value).unwrap_or(usize::MAX)),
            max_payload_bytes: self
                .max_payload_bytes
                .map(|value| usize::try_from(value).unwrap_or(usize::MAX)),
            ttl_ms: self.ttl_ms,
            max_retained_messages: self
                .max_retained_messages
                .map(|value| usize::try_from(value).unwrap_or(usize::MAX)),
            metadata: self.metadata,
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateChannelHttpRequest {
    pub name: Option<String>,
    pub delivery_class: Option<String>,
    pub allowed_protocols: Option<Vec<String>>,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub ttl_ms: Option<u64>,
    pub max_retained_messages: Option<u32>,
    pub metadata: Option<BTreeMap<String, String>>,
}

impl UpdateChannelHttpRequest {
    pub fn into_domain(self) -> DataTransferResult<UpdateChannelRequest> {
        let delivery_class = match self.delivery_class {
            Some(value) => Some(DataDeliveryTier::parse(value.as_str())?),
            None => None,
        };
        let allowed_protocols = match self.allowed_protocols {
            Some(values) => {
                let mut parsed = Vec::with_capacity(values.len());
                for value in values {
                    parsed.push(DataTransportProtocol::parse(value.as_str())?);
                }
                Some(parsed)
            }
            None => None,
        };
        Ok(UpdateChannelRequest {
            name: self.name,
            delivery_class,
            allowed_protocols,
            ttl_ms: self.ttl_ms,
            max_retained_messages: self
                .max_retained_messages
                .map(|value| usize::try_from(value).unwrap_or(usize::MAX)),
            metadata: self.metadata,
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddMemberHttpRequest {
    pub principal_id: String,
    pub principal_kind: Option<String>,
    pub role: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishDataHttpRequest {
    pub client_message_id: Option<String>,
    pub delivery_class: Option<String>,
    pub protocol: Option<String>,
    pub priority: Option<u8>,
    pub content_type: Option<String>,
    pub payload: String,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub ttl_ms: Option<u64>,
    pub exclude_device_id: Option<String>,
}

impl PublishDataHttpRequest {
    pub fn into_domain(self) -> DataTransferResult<PublishRequest> {
        let payload = base64_decode(self.payload.as_str()).ok_or_else(|| {
            DataTransferError::InvalidRequest("payload must be valid base64".into())
        })?;
        let delivery_class = match self.delivery_class.as_deref() {
            Some(value) => Some(DataDeliveryTier::parse(value)?),
            None => None,
        };
        let protocol = match self.protocol.as_deref() {
            Some(value) => Some(DataTransportProtocol::parse(value)?),
            None => None,
        };
        Ok(PublishRequest {
            client_message_id: self.client_message_id,
            delivery_class,
            protocol,
            priority: self.priority,
            content_type: self.content_type,
            payload,
            ttl_ms: self.ttl_ms,
            exclude_device_id: self.exclude_device_id,
        })
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AckDataHttpRequest {
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub acked_seq: u64,
}

// --- CCP business payloads -------------------------------------------------

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSubscribePayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_session_token: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSubscribedPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channels: Vec<ChannelSubscriptionViewWire>,
}

impl DataSubscribedPayload {
    pub fn new(channels: Vec<ChannelSubscriptionView>) -> Self {
        Self {
            frame_type: "data.subscribed".into(),
            channels: channels.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPublishPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_id: String,
    pub client_message_id: Option<String>,
    pub delivery_class: Option<String>,
    pub protocol: Option<String>,
    pub priority: Option<u8>,
    pub content_type: Option<String>,
    pub payload: String,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub ttl_ms: Option<u64>,
    pub exclude_device_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_session_token: Option<String>,
}

impl DataPublishPayload {
    pub fn into_domain(self) -> DataTransferResult<PublishRequest> {
        let request = PublishDataHttpRequest {
            client_message_id: self.client_message_id,
            delivery_class: self.delivery_class,
            protocol: self.protocol,
            priority: self.priority,
            content_type: self.content_type,
            payload: self.payload,
            ttl_ms: self.ttl_ms,
            exclude_device_id: self.exclude_device_id,
        };
        let _ = self.data_session_token;
        request.into_domain()
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPublishedPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub duplicate: bool,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub delivered_links: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub dropped_links: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub payload_omitted: bool,
    pub message: DataMessageView,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPublishChunkPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub upload_id: String,
    pub channel_id: String,
    pub chunk_index: u32,
    pub chunk_count: u32,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_bytes: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub checksum: u64,
    pub client_message_id: Option<String>,
    pub delivery_class: Option<String>,
    pub protocol: Option<String>,
    pub priority: Option<u8>,
    pub content_type: Option<String>,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub ttl_ms: Option<u64>,
    pub exclude_device_id: Option<String>,
    pub payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_session_token: Option<String>,
}

impl DataPublishChunkPayload {
    pub fn metadata_fingerprint(&self) -> DataTransferResult<String> {
        serde_json::to_string(&serde_json::json!({
            "channelId": self.channel_id,
            "clientMessageId": self.client_message_id,
            "deliveryClass": self.delivery_class,
            "protocol": self.protocol,
            "priority": self.priority,
            "contentType": self.content_type,
            "ttlMs": self.ttl_ms,
            "excludeDeviceId": self.exclude_device_id,
        }))
        .map_err(|error| {
            DataTransferError::Internal(format!(
                "serialize publish chunk metadata failed: {error}"
            ))
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPublishChunkAckPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub upload_id: String,
    pub chunk_index: u32,
    pub chunk_count: u32,
}

impl DataPublishedPayload {
    pub fn new(
        message: &DataMessage,
        duplicate: bool,
        delivered_links: usize,
        dropped_links: usize,
    ) -> Self {
        Self {
            frame_type: "data.published".into(),
            duplicate,
            delivered_links: delivered_links as u64,
            dropped_links: dropped_links as u64,
            payload_omitted: false,
            message: DataMessageView::from_message(message),
        }
    }

    /// Compact acknowledgement for chunked publishes: preserves all message
    /// metadata and payload length/checksum but omits the echoed base64 payload
    /// so the response fits any stream or UDP response frame.
    pub fn new_compact(
        message: &DataMessage,
        duplicate: bool,
        delivered_links: usize,
        dropped_links: usize,
    ) -> Self {
        let mut view = DataMessageView::from_message(message);
        view.payload.clear();
        Self {
            frame_type: "data.published".into(),
            duplicate,
            delivered_links: delivered_links as u64,
            dropped_links: dropped_links as u64,
            payload_omitted: true,
            message: view,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataFramePayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_mode: String,
    pub frame: DataMessageView,
}

impl DataFramePayload {
    pub fn new(delivery: &DataDelivery) -> Self {
        Self {
            frame_type: "data.frame".into(),
            channel_mode: delivery.channel_mode.as_str().to_owned(),
            frame: DataMessageView::from_message(delivery.message.as_ref()),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataFragmentPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_id: String,
    pub channel_mode: String,
    pub message_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub seq: u64,
    pub sender_principal_id: String,
    pub sender_principal_kind: String,
    pub sender_device_id: Option<String>,
    pub client_message_id: Option<String>,
    pub delivery_class: DataDeliveryTier,
    pub protocol: DataTransportProtocol,
    pub priority: u8,
    pub content_type: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub created_at_ms: u64,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub expires_at_ms: Option<u64>,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_bytes: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub checksum: u64,
    pub fragment_index: u32,
    pub fragment_count: u32,
    pub payload: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPullPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_id: String,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default
    )]
    pub after_seq: Option<u64>,
    pub limit: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_session_token: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataWindowPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_id: String,
    pub items: Vec<DataMessageView>,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub next_after_seq: u64,
    pub has_more: bool,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub trimmed_through_seq: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub acked_seq: u64,
}

impl DataWindowPayload {
    pub fn new(outcome: PullOutcome) -> Self {
        Self {
            frame_type: "data.window".into(),
            channel_id: outcome.channel_id,
            items: outcome
                .items
                .iter()
                .map(DataMessageView::from_message)
                .collect(),
            next_after_seq: outcome.next_after_seq,
            has_more: outcome.has_more,
            trimmed_through_seq: outcome.trimmed_through_seq,
            acked_seq: outcome.acked_seq,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataAckPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub acked_seq: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_session_token: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataAckedPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub channel_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub acked_seq: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub trimmed_through_seq: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataErrorPayload {
    #[serde(rename = "type")]
    pub frame_type: String,
    pub code: String,
    pub message: String,
    #[serde(
        with = "sdkwork_utils_rust::serde_uint64::option",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub retry_after_ms: Option<u64>,
}

impl DataErrorPayload {
    pub fn from_error(error: &DataTransferError) -> Self {
        Self {
            frame_type: "error".into(),
            code: error.code().to_owned(),
            message: error.to_string(),
            retry_after_ms: error.retry_after_ms(),
        }
    }
}

/// Builds a wire fragment payload from a full message and one payload chunk.
pub fn build_fragment_view(
    message: &DataMessage,
    channel_mode: crate::model::DataChannelMode,
    fragment_index: usize,
    fragment_count: usize,
    fragment_bytes: &[u8],
) -> DataFragmentPayload {
    DataFragmentPayload {
        frame_type: "data.fragment".into(),
        channel_id: message.channel_id.clone(),
        channel_mode: channel_mode.as_str().to_owned(),
        message_id: message.message_id.clone(),
        seq: message.seq,
        sender_principal_id: message.sender_principal_id.clone(),
        sender_principal_kind: message.sender_principal_kind.clone(),
        sender_device_id: message.sender_device_id.clone(),
        client_message_id: message.client_message_id.clone(),
        delivery_class: message.delivery_class,
        protocol: message.protocol,
        priority: message.priority,
        content_type: message.content_type.clone(),
        created_at_ms: message.created_at_ms,
        expires_at_ms: message.expires_at_ms,
        total_bytes: message.payload.len() as u64,
        checksum: message.checksum,
        fragment_index: fragment_index as u32,
        fragment_count: fragment_count as u32,
        payload: base64_encode(fragment_bytes),
    }
}

/// Reassembles a `DataFragmentPayload` into the canonical message view once
/// the final fragment arrives. Returns `None` while fragments are incomplete.
pub fn ingest_fragment_view(
    reassembler: &mut crate::fragment::FragmentReassembler,
    fragment: DataFragmentPayload,
) -> DataTransferResult<Option<DataMessageView>> {
    let payload = base64_decode(fragment.payload.as_str()).ok_or_else(|| {
        DataTransferError::FragmentError("fragment payload must be valid base64".into())
    })?;
    let data_fragment = crate::fragment::DataFragment {
        message_id: fragment.message_id.clone(),
        fragment_index: fragment.fragment_index,
        fragment_count: fragment.fragment_count,
        total_bytes: usize::try_from(fragment.total_bytes).map_err(|_| {
            DataTransferError::FragmentError("fragment total bytes overflow".into())
        })?,
        checksum: fragment.checksum,
        payload,
    };
    let Some(full_payload) = reassembler.ingest(data_fragment)? else {
        return Ok(None);
    };
    if payload_checksum(full_payload.as_slice()) != fragment.checksum {
        return Err(DataTransferError::FragmentError(
            "reassembled payload checksum mismatch".into(),
        ));
    }
    Ok(Some(DataMessageView {
        message_id: fragment.message_id,
        channel_id: fragment.channel_id,
        seq: fragment.seq,
        sender_principal_id: fragment.sender_principal_id,
        sender_principal_kind: fragment.sender_principal_kind,
        sender_device_id: fragment.sender_device_id,
        client_message_id: fragment.client_message_id,
        delivery_class: fragment.delivery_class,
        protocol: fragment.protocol,
        priority: fragment.priority,
        content_type: fragment.content_type,
        payload: base64_encode(full_payload.as_slice()),
        payload_bytes: full_payload.len() as u64,
        created_at_ms: fragment.created_at_ms,
        expires_at_ms: fragment.expires_at_ms,
        checksum: fragment.checksum,
    }))
}

/// Validates and extracts a base64 payload without constructing a full request.
pub fn decode_base64_payload(value: &str) -> DataTransferResult<Vec<u8>> {
    base64_decode(value)
        .ok_or_else(|| DataTransferError::InvalidRequest("payload must be valid base64".into()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPageInfoView {
    pub mode: String,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataChannelListData {
    pub items: Vec<DataChannelView>,
    pub page_info: DataPageInfoView,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataMemberListData {
    pub items: Vec<DataMemberView>,
    pub page_info: DataPageInfoView,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataPublishResultView {
    pub duplicate: bool,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub delivered_links: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub dropped_links: u64,
    pub message: DataMessageView,
}

impl DataPublishResultView {
    pub fn new(outcome: &crate::model::PublishOutcome) -> Self {
        Self {
            duplicate: outcome.duplicate,
            delivered_links: outcome.delivered_links as u64,
            dropped_links: outcome.dropped_links as u64,
            message: DataMessageView::from_message(&outcome.message),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataMessageListData {
    pub channel_id: String,
    pub items: Vec<DataMessageView>,
    pub page_info: DataPageInfoView,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub trimmed_through_seq: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub acked_seq: u64,
}

impl DataMessageListData {
    pub fn new(outcome: PullOutcome) -> Self {
        let next_cursor = if outcome.has_more || !outcome.items.is_empty() {
            Some(encode_message_cursor(outcome.next_after_seq))
        } else {
            None
        };
        let items: Vec<DataMessageView> = outcome
            .items
            .iter()
            .map(DataMessageView::from_message)
            .collect();
        Self {
            channel_id: outcome.channel_id,
            items,
            page_info: DataPageInfoView {
                mode: "cursor".into(),
                next_cursor,
                has_more: outcome.has_more,
            },
            trimmed_through_seq: outcome.trimmed_through_seq,
            acked_seq: outcome.acked_seq,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataAckView {
    pub channel_id: String,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub acked_seq: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub trimmed_through_seq: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataChannelDeleteView {
    pub channel_id: String,
    pub deleted: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataTransferStatsView {
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub channel_count: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub active_link_count: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_channels_created: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_channels_deleted: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_messages_published: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_message_bytes: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_deliveries: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_realtime_dropped: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_backpressure_dropped: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_rate_limited: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_duplicates: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub total_trimmed_messages: u64,
    #[serde(with = "sdkwork_utils_rust::serde_uint64")]
    pub pending_messages: u64,
}

impl From<crate::model::DataTransferStats> for DataTransferStatsView {
    fn from(stats: crate::model::DataTransferStats) -> Self {
        Self {
            channel_count: stats.channel_count,
            active_link_count: stats.active_link_count,
            total_channels_created: stats.total_channels_created,
            total_channels_deleted: stats.total_channels_deleted,
            total_messages_published: stats.total_messages_published,
            total_message_bytes: stats.total_message_bytes,
            total_deliveries: stats.total_deliveries,
            total_realtime_dropped: stats.total_realtime_dropped,
            total_backpressure_dropped: stats.total_backpressure_dropped,
            total_rate_limited: stats.total_rate_limited,
            total_duplicates: stats.total_duplicates,
            total_trimmed_messages: stats.total_trimmed_messages,
            pending_messages: stats.pending_messages,
        }
    }
}

pub fn encode_message_cursor(seq: u64) -> String {
    format!("dm1.{}", sdkwork_utils_rust::base64url_encode(seq.to_string().as_bytes()))
}

pub fn decode_message_cursor(cursor: &str) -> DataTransferResult<u64> {
    let encoded = cursor.strip_prefix("dm1.").ok_or_else(|| {
        DataTransferError::InvalidRequest("cursor is not a data message cursor".into())
    })?;
    let bytes = sdkwork_utils_rust::base64url_decode(encoded).ok_or_else(|| {
        DataTransferError::InvalidRequest("cursor encoding is invalid".into())
    })?;
    let text = String::from_utf8(bytes)
        .map_err(|_| DataTransferError::InvalidRequest("cursor must be utf-8".into()))?;
    text.parse::<u64>()
        .map_err(|_| DataTransferError::InvalidRequest("cursor sequence is invalid".into()))
}
