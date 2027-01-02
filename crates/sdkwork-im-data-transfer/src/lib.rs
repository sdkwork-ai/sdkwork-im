//! Generic tiered data transfer engine for SDKWork IM.
//!
//! The engine provides channel-based data transfer with three delivery tiers
//! (`realtime`, `standard`, `bulk`), direct/group/broadcast addressing,
//! transport protocol negotiation (UDP/TCP/QUIC/WebSocket/HTTP), bounded
//! retention, acknowledgement cursors, idempotent publishing, per-principal
//! rate limiting, and backpressure-aware fanout to connected transport links.

pub mod cluster;
pub mod config;
pub mod error;
pub mod persistence;
pub mod fragment;
pub mod model;
pub mod runtime;
pub mod upload;
pub mod wire;

pub use cluster::{DataTransferClusterEvent, DataTransferClusterTransport};
pub use config::DataTransferConfig;
pub use persistence::{
    DATA_TRANSFER_SNAPSHOT_SCHEMA_VERSION, DataChannelSnapshot, DataTransferSnapshot,
    DataTransferSnapshotStore, JsonFileSnapshotStore,
};
pub use error::{DataTransferError, DataTransferResult};
pub use fragment::{
    DataFragment, FragmentReassembler, fragment_payload, payload_checksum,
};
pub use model::{
    ChannelMemberView, ChannelSubscriptionView, CreateChannelOutcome, CreateChannelRequest,
    DataCaller, DataChannel, DataChannelMode, DataDelivery, DataDeliveryTier, DataMember,
    DataMemberRole, DataMessage, DataTransferStats, DataTransportProtocol, ListChannelsOutcome,
    ListMembersOutcome, PublishOutcome, PublishRequest, PullOutcome, UpdateChannelRequest,
};
pub use runtime::{
    DataLinkReceiver, DataLinkRegistration, DataLinkTryRecvError, DataTransferRuntime, LinkKey,
};
pub use upload::PublishUploadAssembler;
