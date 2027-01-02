use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dashmap::DashMap;
use sdkwork_utils_rust::{base64url_decode, base64url_encode};
use tokio::sync::Notify;

use crate::cluster::{DataTransferClusterEvent, DataTransferClusterTransport};
use crate::config::DataTransferConfig;
use crate::error::{DataTransferError, DataTransferResult};
use crate::fragment::payload_checksum;
use crate::fragment::DataFragment;
use crate::model::{
    ChannelMemberView, ChannelSubscriptionView, CreateChannelOutcome, CreateChannelRequest,
    DataCaller, DataChannel, DataChannelMode, DataDelivery, DataDeliveryTier, DataMember,
    DataMemberRole, DataMessage, DataTransferStats, DataTransportProtocol, ListChannelsOutcome,
    ListMembersOutcome, PublishOutcome, PublishRequest, PullOutcome, UpdateChannelRequest,
};
use crate::persistence::{
    DATA_TRANSFER_SNAPSHOT_SCHEMA_VERSION, DataChannelSnapshot, DataTransferSnapshot,
    DataTransferSnapshotStore, JsonFileSnapshotStore,
};
use crate::upload::PublishUploadAssembler;

const DEFAULT_PAGE_SIZE: usize = 20;
const MAX_PAGE_SIZE: usize = 200;
const MAX_NAME_BYTES: usize = 128;
const MAX_CONTENT_TYPE_BYTES: usize = 128;
const MAX_METADATA_ENTRIES: usize = 32;
const MAX_METADATA_KEY_BYTES: usize = 64;
const MAX_METADATA_VALUE_BYTES: usize = 256;
const MAX_CLIENT_MESSAGE_ID_BYTES: usize = 128;
const MAX_PRINCIPAL_ID_BYTES: usize = 128;
const MAX_PRINCIPAL_KIND_BYTES: usize = 64;
const MAX_SUBSCRIBED_CHANNELS_PER_LINK: usize = 1_024;
const MAX_PRIORITY: u8 = 255;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LinkKey {
    pub tenant_id: String,
    pub organization_id: String,
    pub principal_id: String,
    pub principal_kind: String,
    pub device_id: String,
}

impl LinkKey {
    pub fn new(caller: &DataCaller, device_id: &str) -> Self {
        Self {
            tenant_id: caller.tenant_id.clone(),
            organization_id: caller.organization_id.clone(),
            principal_id: caller.principal_id.clone(),
            principal_kind: caller.principal_kind.clone(),
            device_id: device_id.to_owned(),
        }
    }
}

struct LinkEntry {
    generation: u64,
    sender: LinkSender,
    channels: HashSet<String>,
}

#[derive(Default)]
struct LinkQueueState {
    realtime: VecDeque<DataDelivery>,
    standard: VecDeque<DataDelivery>,
    bulk: VecDeque<DataDelivery>,
    closed: bool,
}

struct LinkQueueShared {
    state: Mutex<LinkQueueState>,
    notify: Notify,
    realtime_capacity: usize,
    standard_capacity: usize,
    bulk_capacity: usize,
}

enum LinkEnqueueOutcome {
    Accepted,
    AcceptedWithDrop,
    Dropped,
    Closed,
}

struct LinkSender {
    shared: Arc<LinkQueueShared>,
}

fn enqueue_shared(
    shared: &LinkQueueShared,
    tier: DataDeliveryTier,
    delivery: DataDelivery,
) -> LinkEnqueueOutcome {
    let mut state = match shared.state.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if state.closed {
        return LinkEnqueueOutcome::Closed;
    }
    let outcome = match tier {
        DataDeliveryTier::Realtime => {
            if state.realtime.len() >= shared.realtime_capacity {
                state.realtime.pop_front();
                state.realtime.push_back(delivery);
                LinkEnqueueOutcome::AcceptedWithDrop
            } else {
                state.realtime.push_back(delivery);
                LinkEnqueueOutcome::Accepted
            }
        }
        DataDeliveryTier::Standard => {
            if state.standard.len() >= shared.standard_capacity {
                LinkEnqueueOutcome::Dropped
            } else {
                state.standard.push_back(delivery);
                LinkEnqueueOutcome::Accepted
            }
        }
        DataDeliveryTier::Bulk => {
            if state.bulk.len() >= shared.bulk_capacity {
                LinkEnqueueOutcome::Dropped
            } else {
                state.bulk.push_back(delivery);
                LinkEnqueueOutcome::Accepted
            }
        }
    };
    let wake = !matches!(outcome, LinkEnqueueOutcome::Dropped);
    drop(state);
    if wake {
        shared.notify.notify_one();
    }
    outcome
}

impl Drop for LinkSender {
    fn drop(&mut self) {
        let mut state = match self.shared.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        state.closed = true;
        drop(state);
        self.shared.notify.notify_one();
    }
}

fn pop_next_delivery(state: &mut LinkQueueState) -> Option<DataDelivery> {
    state
        .realtime
        .pop_front()
        .or_else(|| state.standard.pop_front())
        .or_else(|| state.bulk.pop_front())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataLinkTryRecvError {
    Empty,
    Disconnected,
}

impl fmt::Display for DataLinkTryRecvError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("data link queue is empty"),
            Self::Disconnected => formatter.write_str("data link queue is disconnected"),
        }
    }
}

impl std::error::Error for DataLinkTryRecvError {}

/// Priority-ordered receiver for one connected transport link.
///
/// Realtime frames are drained first and use a drop-oldest bounded ring so
/// position/state updates stay fresh. Standard and bulk frames use separate
/// bounded lanes and drop-newest on overflow, so a bulk burst can never evict
/// realtime frames or exhaust the realtime lane.
pub struct DataLinkReceiver {
    shared: Arc<LinkQueueShared>,
}

impl DataLinkReceiver {
    pub async fn recv(&mut self) -> Option<DataDelivery> {
        loop {
            let notified = self.shared.notify.notified();
            {
                let mut state = match self.shared.state.lock() {
                    Ok(guard) => guard,
                    Err(poisoned) => poisoned.into_inner(),
                };
                if let Some(delivery) = pop_next_delivery(&mut state) {
                    return Some(delivery);
                }
                if state.closed {
                    return None;
                }
            }
            notified.await;
        }
    }

    pub fn try_recv(&mut self) -> Result<DataDelivery, DataLinkTryRecvError> {
        let mut state = match self.shared.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(delivery) = pop_next_delivery(&mut state) {
            return Ok(delivery);
        }
        if state.closed {
            Err(DataLinkTryRecvError::Disconnected)
        } else {
            Err(DataLinkTryRecvError::Empty)
        }
    }
}

fn create_link_queue(base_capacity: usize) -> (LinkSender, DataLinkReceiver) {
    let realtime_capacity = base_capacity.max(1);
    let standard_capacity = base_capacity.max(16);
    let bulk_capacity = (base_capacity / 2).max(8);
    let shared = Arc::new(LinkQueueShared {
        state: Mutex::new(LinkQueueState::default()),
        notify: Notify::new(),
        realtime_capacity,
        standard_capacity,
        bulk_capacity,
    });
    (
        LinkSender {
            shared: Arc::clone(&shared),
        },
        DataLinkReceiver { shared },
    )
}

struct LinkRegistrationInner {
    internal: Arc<DataTransferRuntimeInner>,
    key: LinkKey,
    generation: u64,
    publish_uploads: Mutex<PublishUploadAssembler>,
}

impl Drop for LinkRegistrationInner {
    fn drop(&mut self) {
        self.internal
            .unregister_link(self.key.clone(), self.generation);
    }
}

/// Registration for one connected transport link (WebSocket, TCP, QUIC, ...).
/// Dropping the last clone removes the link from the fanout table.
#[derive(Clone)]
pub struct DataLinkRegistration {
    inner: Arc<LinkRegistrationInner>,
}

impl DataLinkRegistration {
    pub fn key(&self) -> &LinkKey {
        &self.inner.key
    }

    /// Feeds one chunk of a client-initiated chunked publish into this link's
    /// bounded upload assembler. Returns `Some(payload)` when all chunks have
    /// arrived and the checksum matches.
    pub fn ingest_publish_chunk(
        &self,
        upload_id: &str,
        metadata_fingerprint: &str,
        fragment: DataFragment,
    ) -> DataTransferResult<Option<Vec<u8>>> {
        let mut assembler = self.inner.publish_uploads.lock().map_err(|_| {
            DataTransferError::Internal("publish upload assembler lock poisoned".into())
        })?;
        assembler.ingest(upload_id, metadata_fingerprint, fragment)
    }
}

struct ChannelCell {
    state: Mutex<ChannelState>,
}

struct ChannelState {
    channel: DataChannel,
    members: HashMap<String, DataMember>,
    /// Subscribed links for this channel keyed by link identity. Weak
    /// references ensure a closed/removed link never keeps its queue alive or
    /// receives fanout. This index makes publish O(subscribers on the channel)
    /// instead of O(all links on the node), which is required for massive
    /// concurrent game/world channels.
    subscribers: HashMap<LinkKey, Weak<LinkQueueShared>>,
    seq: u64,
    log: VecDeque<DataMessage>,
    dedup: HashMap<String, u64>,
    dedup_order: VecDeque<String>,
    cursors: HashMap<String, u64>,
    trimmed_through_seq: u64,
}

struct TokenBucket {
    tokens: f64,
    last_refill: Instant,
    rate_per_second: f64,
    burst: f64,
}

impl TokenBucket {
    fn new(rate_per_second: f64, burst: f64) -> Self {
        Self {
            tokens: burst,
            last_refill: Instant::now(),
            rate_per_second,
            burst,
        }
    }

    fn try_acquire(&mut self, now: Instant) -> Result<(), u64> {
        let elapsed = now.saturating_duration_since(self.last_refill).as_secs_f64();
        if elapsed > 0.0 {
            self.tokens = (self.tokens + elapsed * self.rate_per_second).min(self.burst);
            self.last_refill = now;
        }
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            return Ok(());
        }
        let deficit = 1.0 - self.tokens;
        let wait_secs = if self.rate_per_second > 0.0 {
            deficit / self.rate_per_second
        } else {
            1.0
        };
        let retry_after_ms = (wait_secs * 1000.0).ceil().max(1.0) as u64;
        Err(retry_after_ms)
    }
}

struct Metrics {
    last_activity_ms: AtomicU64,
    total_channels_created: AtomicU64,
    total_channels_deleted: AtomicU64,
    total_messages_published: AtomicU64,
    total_message_bytes: AtomicU64,
    total_deliveries: AtomicU64,
    total_realtime_dropped: AtomicU64,
    total_backpressure_dropped: AtomicU64,
    total_rate_limited: AtomicU64,
    total_duplicates: AtomicU64,
    total_trimmed_messages: AtomicU64,
}

impl Default for Metrics {
    fn default() -> Self {
        Self {
            last_activity_ms: AtomicU64::new(0),
            total_channels_created: AtomicU64::new(0),
            total_channels_deleted: AtomicU64::new(0),
            total_messages_published: AtomicU64::new(0),
            total_message_bytes: AtomicU64::new(0),
            total_deliveries: AtomicU64::new(0),
            total_realtime_dropped: AtomicU64::new(0),
            total_backpressure_dropped: AtomicU64::new(0),
            total_rate_limited: AtomicU64::new(0),
            total_duplicates: AtomicU64::new(0),
            total_trimmed_messages: AtomicU64::new(0),
        }
    }
}

type MetricsScopeKey = (String, String, String);

struct DataTransferRuntimeInner {
    config: DataTransferConfig,
    node_id: String,
    snapshot_store: Option<Arc<dyn DataTransferSnapshotStore>>,
    cluster_transport: Option<Arc<dyn DataTransferClusterTransport>>,
    channels: DashMap<String, Arc<ChannelCell>>,
    direct_channels: DashMap<String, String>,
    tenant_counts: DashMap<String, Arc<Mutex<usize>>>,
    total_channels: AtomicUsize,
    links: DashMap<LinkKey, LinkEntry>,
    rate_buckets: DashMap<String, TokenBucket>,
    next_link_generation: AtomicU64,
    scope_metrics: DashMap<MetricsScopeKey, Arc<Metrics>>,
    direct_channel_locks: Vec<Mutex<()>>,
}

impl DataTransferRuntimeInner {
    fn metrics_for(
        &self,
        tenant_id: &str,
        organization_id: &str,
        principal_id: &str,
    ) -> Arc<Metrics> {
        let key = (
            tenant_id.to_owned(),
            organization_id.to_owned(),
            principal_id.to_owned(),
        );
        let now = now_ms();
        if let Some(metrics) = self.scope_metrics.get(&key) {
            metrics
                .value()
                .last_activity_ms
                .store(now, Ordering::Relaxed);
            return Arc::clone(metrics.value());
        }
        if self.scope_metrics.len() >= self.config.max_metric_scopes {
            self.evict_scope_metrics();
        }
        let metrics = self
            .scope_metrics
            .entry(key)
            .or_insert_with(|| Arc::new(Metrics::default()))
            .value()
            .clone();
        metrics
            .last_activity_ms
            .store(now, Ordering::Relaxed);
        metrics
    }

    fn evict_scope_metrics(&self) {
        let max_entries = self.config.max_metric_scopes.max(1);
        let remove_count = (max_entries / 10).max(1);
        let mut candidates: Vec<(MetricsScopeKey, u64)> = self
            .scope_metrics
            .iter()
            .map(|entry| (entry.key().clone(), entry.value().last_activity_ms.load(Ordering::Relaxed)))
            .collect();
        candidates.sort_by_key(|(_, activity)| *activity);
        for (key, _) in candidates.into_iter().take(remove_count) {
            self.scope_metrics.remove(&key);
        }
    }
}

/// Generic data transfer engine shared by HTTP management routes, CCP stream
/// links (WebSocket/TCP/QUIC), and UDP datagram ingress.
#[derive(Clone)]
pub struct DataTransferRuntime {
    inner: Arc<DataTransferRuntimeInner>,
}

impl DataTransferRuntime {
    pub fn new(config: DataTransferConfig) -> Self {
        Self {
            inner: Arc::new(DataTransferRuntimeInner {
                config,
                node_id: "local".to_owned(),
                snapshot_store: None,
                cluster_transport: None,
                channels: DashMap::new(),
                direct_channels: DashMap::new(),
                tenant_counts: DashMap::new(),
                total_channels: AtomicUsize::new(0),
                links: DashMap::new(),
                rate_buckets: DashMap::new(),
                next_link_generation: AtomicU64::new(1),
                scope_metrics: DashMap::new(),
                direct_channel_locks: (0..64).map(|_| Mutex::new(())).collect(),
            }),
        }
    }

    pub fn from_env() -> Self {
        let mut runtime = Self::new(DataTransferConfig::from_env());
        if let Ok(node_id) = std::env::var("SDKWORK_IM_DATA_TRANSFER_NODE_ID")
            && !node_id.trim().is_empty()
        {
            runtime = runtime.with_node_id(node_id.trim().to_owned());
        }
        if let Ok(snapshot_path) = std::env::var("SDKWORK_IM_DATA_TRANSFER_SNAPSHOT_PATH")
            && !snapshot_path.trim().is_empty()
        {
            runtime =
                runtime.with_snapshot_store(Arc::new(JsonFileSnapshotStore::new(
                    snapshot_path.trim().to_owned(),
                )));
            if let Err(error) = runtime.load_snapshot() {
                tracing::warn!(
                    target: "sdkwork.im",
                    event = "im.data_transfer.snapshot_load_failed",
                    error = %error,
                );
            }
        }
        runtime
    }

    pub fn with_node_id(mut self, node_id: impl Into<String>) -> Self {
        let inner = Arc::get_mut(&mut self.inner)
            .expect("data transfer runtime configuration requires a unique runtime");
        inner.node_id = node_id.into();
        self
    }

    pub fn with_snapshot_store(
        mut self,
        store: Arc<dyn DataTransferSnapshotStore>,
    ) -> Self {
        let inner = Arc::get_mut(&mut self.inner)
            .expect("data transfer runtime configuration requires a unique runtime");
        inner.snapshot_store = Some(store);
        self
    }

    pub fn with_cluster_transport(
        mut self,
        transport: Arc<dyn DataTransferClusterTransport>,
    ) -> Self {
        let inner = Arc::get_mut(&mut self.inner)
            .expect("data transfer runtime configuration requires a unique runtime");
        inner.cluster_transport = Some(transport);
        self
    }

    pub fn node_id(&self) -> &str {
        self.inner.node_id.as_str()
    }

    /// Restores channels, memberships, retained messages, idempotency keys and
    /// acknowledgement cursors from the configured snapshot store.
    pub fn load_snapshot(&self) -> DataTransferResult<()> {
        let Some(store) = self.inner.snapshot_store.as_ref() else {
            return Ok(());
        };
        let Some(raw) = store
            .load_snapshot()
            .map_err(|error| DataTransferError::Internal(error))?
        else {
            return Ok(());
        };
        if raw.trim().is_empty() {
            return Ok(());
        }
        let snapshot: DataTransferSnapshot = serde_json::from_str(&raw).map_err(|error| {
            DataTransferError::Internal(format!(
                "failed to parse data transfer snapshot: {error}"
            ))
        })?;
        if snapshot.schema_version != DATA_TRANSFER_SNAPSHOT_SCHEMA_VERSION {
            return Err(DataTransferError::Internal(format!(
                "unsupported data transfer snapshot schema version {}",
                snapshot.schema_version
            )));
        }
        for channel_snapshot in snapshot.channels {
            let channel = channel_snapshot.channel;
            let channel_id = channel.channel_id.clone();
            if self.inner.channels.contains_key(channel_id.as_str()) {
                continue;
            }
            let tenant_counter = self
                .inner
                .tenant_counts
                .entry(channel.tenant_id.clone())
                .or_insert_with(|| Arc::new(Mutex::new(0)))
                .clone();
            if let Ok(mut count) = tenant_counter.lock() {
                *count += 1;
            }
            self.inner.total_channels.fetch_add(1, Ordering::Relaxed);
            let mut members = HashMap::with_capacity(channel_snapshot.members.len());
            for member in channel_snapshot.members {
                members.insert(member.principal_id.clone(), member);
            }
            let mut dedup = HashMap::new();
            let mut dedup_order = VecDeque::new();
            for (key, seq) in channel_snapshot.dedup {
                dedup.insert(key, seq);
            }
            for key in channel_snapshot.dedup_order {
                dedup_order.push_back(key);
            }
            let mut cursors = HashMap::new();
            for (principal_id, seq) in channel_snapshot.cursors {
                cursors.insert(principal_id, seq);
            }
            let mut log = VecDeque::new();
            for message in channel_snapshot.log {
                log.push_back(message);
            }
            let direct_key = channel.direct_key.clone();
            let cell = Arc::new(ChannelCell {
                state: Mutex::new(ChannelState {
                    channel,
                    members,
                    subscribers: HashMap::new(),
                    seq: channel_snapshot.seq,
                    log,
                    dedup,
                    dedup_order,
                    cursors,
                    trimmed_through_seq: channel_snapshot.trimmed_through_seq,
                }),
            });
            self.inner.channels.insert(channel_id.clone(), cell);
            if let Some(key) = direct_key {
                self.inner.direct_channels.insert(key, channel_id);
            }
        }
        Ok(())
    }

    /// Persists a consistent snapshot of all channels to the configured store.
    pub fn persist_snapshot(&self) -> DataTransferResult<()> {
        let Some(store) = self.inner.snapshot_store.as_ref() else {
            return Ok(());
        };
        let mut channels = Vec::new();
        for entry in self.inner.channels.iter() {
            let state = lock_channel(entry.value().as_ref())?;
            channels.push(DataChannelSnapshot {
                channel: state.channel.clone(),
                members: state.members.values().cloned().collect(),
                seq: state.seq,
                log: state.log.iter().cloned().collect(),
                cursors: state
                    .cursors
                    .iter()
                    .map(|(principal_id, seq)| (principal_id.clone(), *seq))
                    .collect(),
                trimmed_through_seq: state.trimmed_through_seq,
                dedup: state
                    .dedup
                    .iter()
                    .map(|(key, seq)| (key.clone(), *seq))
                    .collect(),
                dedup_order: state.dedup_order.iter().cloned().collect(),
            });
        }
        let snapshot = DataTransferSnapshot {
            schema_version: DATA_TRANSFER_SNAPSHOT_SCHEMA_VERSION,
            channels,
        };
        let raw = serde_json::to_string(&snapshot).map_err(|error| {
            DataTransferError::Internal(format!(
                "failed to serialize data transfer snapshot: {error}"
            ))
        })?;
        store
            .save_snapshot(&raw)
            .map_err(DataTransferError::Internal)
    }

    fn persist_snapshot_best_effort(&self) {
        if let Err(error) = self.persist_snapshot() {
            tracing::warn!(
                target: "sdkwork.im",
                event = "im.data_transfer.snapshot_persist_failed",
                node_id = %self.inner.node_id,
                error = %error,
            );
        }
    }

    fn publish_cluster_event(&self, event: DataTransferClusterEvent) {
        let Some(transport) = self.inner.cluster_transport.as_ref() else {
            return;
        };
        if let Err(error) = transport.publish_event(event) {
            tracing::warn!(
                target: "sdkwork.im",
                event = "im.data_transfer.cluster_publish_failed",
                node_id = %self.inner.node_id,
                error = %error,
            );
        }
    }

    fn publish_cluster_channel_upsert(&self, channel: &DataChannel) {
        self.publish_cluster_event(DataTransferClusterEvent::ChannelUpsert {
            origin_node_id: self.inner.node_id.clone(),
            channel: channel.clone(),
        });
    }

    fn publish_cluster_member_upsert(&self, channel_id: &str, member: &DataMember) {
        self.publish_cluster_event(DataTransferClusterEvent::MemberUpsert {
            origin_node_id: self.inner.node_id.clone(),
            channel_id: channel_id.to_owned(),
            member: member.clone(),
        });
    }

    pub fn config(&self) -> &DataTransferConfig {
        &self.inner.config
    }

    pub fn check_ready(&self) -> DataTransferResult<()> {
        if self.inner.config.max_total_channels == 0 {
            return Err(DataTransferError::Internal(
                "data transfer capacity configuration is invalid".into(),
            ));
        }
        Ok(())
    }

    pub fn create_channel(
        &self,
        caller: &DataCaller,
        request: CreateChannelRequest,
    ) -> DataTransferResult<CreateChannelOutcome> {
        validate_caller(caller)?;
        if let Some(name) = request.name.as_deref() {
            validate_optional_string("name", name, MAX_NAME_BYTES)?;
        }
        validate_metadata(&request.metadata)?;
        let tier = request.delivery_class.unwrap_or(DataDeliveryTier::Realtime);
        let mut protocols = request
            .allowed_protocols
            .clone()
            .unwrap_or_else(|| tier.default_protocols());
        if protocols.is_empty() {
            return Err(DataTransferError::InvalidRequest(
                "allowedProtocols must not be empty".into(),
            ));
        }
        protocols.sort_by_key(|protocol| protocol.as_str());
        protocols.dedup();
        for protocol in &protocols {
            protocol.validate_for_tier(tier)?;
        }
        validate_game_profile_metadata(&request.metadata, request.mode, tier, &protocols)?;

        let direct_key = if request.mode == DataChannelMode::Direct {
            let peer = request
                .direct_peer_principal_id
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    DataTransferError::InvalidRequest(
                        "directPeerPrincipalId is required for direct channels".into(),
                    )
                })?;
            validate_identifier("directPeerPrincipalId", peer)?;
            if let Some(kind) = request.direct_peer_principal_kind.as_deref() {
                validate_bounded_identifier(
                    "directPeerPrincipalKind",
                    kind,
                    MAX_PRINCIPAL_KIND_BYTES,
                )?;
            }
            if peer == caller.principal_id {
                return Err(DataTransferError::InvalidRequest(
                    "direct channel peer must differ from the caller".into(),
                ));
            }
            let mut members = vec![caller.principal_id.as_str(), peer];
            members.sort_unstable();
            Some(format!(
                "{}:{}:{}:{}",
                caller.tenant_id, caller.organization_id, members[0], members[1]
            ))
        } else {
            if request.direct_peer_principal_id.is_some() {
                return Err(DataTransferError::InvalidRequest(
                    "directPeerPrincipalId is only valid for direct channels".into(),
                ));
            }
            None
        };

        let _direct_guard = match direct_key.as_deref() {
            Some(key) => {
                let shard = direct_key_shard(key, self.inner.direct_channel_locks.len());
                let guard = self.inner.direct_channel_locks[shard]
                    .lock()
                    .map_err(|_| {
                        DataTransferError::Internal(
                            "direct channel creation lock poisoned".into(),
                        )
                    })?;
                if let Some(existing_id) = self.inner.direct_channels.get(key)
                    && let Some(cell) = self.inner.channels.get(existing_id.value().as_str())
                {
                    let state = lock_channel(cell.value())?;
                    self.verify_scope(&state.channel, caller)?;
                    return Ok(CreateChannelOutcome {
                        channel: state.channel.clone(),
                        created: false,
                    });
                }
                Some(guard)
            }
            None => None,
        };

        let max_members_limit = self.inner.config.max_members_for_mode(request.mode);
        let max_members = match request.max_members {
            Some(value) => {
                if value == 0 {
                    return Err(DataTransferError::InvalidRequest(
                        "maxMembers must be greater than zero".into(),
                    ));
                }
                if value > max_members_limit {
                    return Err(DataTransferError::InvalidRequest(format!(
                        "maxMembers exceeds configured limit of {max_members_limit}"
                    )));
                }
                if request.mode == DataChannelMode::Direct && value != 2 {
                    return Err(DataTransferError::InvalidRequest(
                        "direct channels always have exactly 2 members".into(),
                    ));
                }
                value
            }
            None => {
                if request.mode == DataChannelMode::Direct {
                    2
                } else {
                    max_members_limit
                }
            }
        };
        let max_payload_cap = self.inner.config.max_payload_for_tier(tier);
        let max_payload_bytes = match request.max_payload_bytes {
            Some(value) => {
                if value == 0 {
                    return Err(DataTransferError::InvalidRequest(
                        "maxPayloadBytes must be greater than zero".into(),
                    ));
                }
                if value > max_payload_cap || value > self.inner.config.max_payload_bytes_cap {
                    return Err(DataTransferError::PayloadTooLarge {
                        max: max_payload_cap.min(self.inner.config.max_payload_bytes_cap),
                        actual: value,
                    });
                }
                value
            }
            None => max_payload_cap,
        };
        let ttl_ms = match request.ttl_ms {
            Some(value) => {
                if value == 0 {
                    return Err(DataTransferError::InvalidRequest(
                        "ttlMs must be greater than zero".into(),
                    ));
                }
                value
            }
            None => self.inner.config.default_ttl_for_tier(tier),
        };
        let max_retained = match request.max_retained_messages {
            Some(value) => {
                if value == 0 {
                    return Err(DataTransferError::InvalidRequest(
                        "maxRetainedMessages must be greater than zero".into(),
                    ));
                }
                value.min(self.inner.config.max_queued_messages_per_channel)
            }
            None => self
                .inner
                .config
                .default_retained_for_tier(tier)
                .min(self.inner.config.max_queued_messages_per_channel),
        };

        let tenant_counter = self
            .inner
            .tenant_counts
            .entry(caller.tenant_id.clone())
            .or_insert_with(|| Arc::new(Mutex::new(0)))
            .clone();
        let mut tenant_count = tenant_counter
            .lock()
            .map_err(|_| DataTransferError::Internal("tenant channel counter poisoned".into()))?;
        if *tenant_count >= self.inner.config.max_channels_per_tenant {
            return Err(DataTransferError::CapacityExceeded(
                "tenant channel limit reached",
            ));
        }
        let mut total_now = self.inner.total_channels.load(Ordering::Relaxed);
        loop {
            if total_now >= self.inner.config.max_total_channels {
                return Err(DataTransferError::CapacityExceeded(
                    "node channel limit reached",
                ));
            }
            match self.inner.total_channels.compare_exchange_weak(
                total_now,
                total_now + 1,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(actual) => total_now = actual,
            }
        }
        *tenant_count += 1;

        let now_ms = now_ms();
        let channel_id = generate_id("dch");
        let mut members = HashMap::new();
        members.insert(
            caller.principal_id.clone(),
            DataMember {
                channel_id: channel_id.clone(),
                principal_id: caller.principal_id.clone(),
                principal_kind: caller.principal_kind.clone(),
                role: DataMemberRole::Owner,
                joined_at_ms: now_ms,
            },
        );
        if request.mode == DataChannelMode::Direct
            && let Some(peer) = request.direct_peer_principal_id.as_deref()
        {
            let peer_kind = request
                .direct_peer_principal_kind
                .clone()
                .unwrap_or_else(|| "user".to_owned());
            members.insert(
                peer.to_owned(),
                DataMember {
                    channel_id: channel_id.clone(),
                    principal_id: peer.to_owned(),
                    principal_kind: peer_kind,
                    role: DataMemberRole::Member,
                    joined_at_ms: now_ms,
                },
            );
        }
        let channel = DataChannel {
            channel_id: channel_id.clone(),
            tenant_id: caller.tenant_id.clone(),
            organization_id: caller.organization_id.clone(),
            name: request.name,
            mode: request.mode,
            delivery_class: tier,
            allowed_protocols: protocols,
            max_members,
            max_payload_bytes,
            ttl_ms,
            max_retained_messages: max_retained,
            created_by: caller.principal_id.clone(),
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
            direct_key: direct_key.clone(),
            metadata: request.metadata,
        };
        let member_snapshots: Vec<DataMember> = members.values().cloned().collect();
        let cell = Arc::new(ChannelCell {
            state: Mutex::new(ChannelState {
                channel: channel.clone(),
                members,
                subscribers: HashMap::new(),
                seq: 0,
                log: VecDeque::new(),
                dedup: HashMap::new(),
                dedup_order: VecDeque::new(),
                cursors: HashMap::new(),
                trimmed_through_seq: 0,
            }),
        });
        self.inner.channels.insert(channel_id.clone(), cell);
        if let Some(key) = direct_key {
            self.inner.direct_channels.insert(key, channel_id.clone());
        }
        self.inner
            .metrics_for(
                &caller.tenant_id,
                &caller.organization_id,
                &caller.principal_id,
            )
            .total_channels_created
            .fetch_add(1, Ordering::Relaxed);
        self.publish_cluster_channel_upsert(&channel);
        for member in &member_snapshots {
            self.publish_cluster_member_upsert(&channel_id, member);
        }
        self.persist_snapshot_best_effort();
        Ok(CreateChannelOutcome {
            channel,
            created: true,
        })
    }

    pub fn get_channel(
        &self,
        caller: &DataCaller,
        channel_id: &str,
    ) -> DataTransferResult<DataChannel> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        let cell = self.channel_cell(channel_id)?;
        let state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        if !state.members.contains_key(caller.principal_id.as_str()) {
            return Err(DataTransferError::AccessDenied);
        }
        Ok(state.channel.clone())
    }

    pub fn update_channel(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        request: UpdateChannelRequest,
    ) -> DataTransferResult<DataChannel> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        if let Some(name) = request.name.as_deref() {
            validate_optional_string("name", name, MAX_NAME_BYTES)?;
        }
        if let Some(metadata) = request.metadata.as_ref() {
            validate_metadata(metadata)?;
        }
        let cell = self.channel_cell(channel_id)?;
        let mut state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        let role = member_role(&state.members, caller.principal_id.as_str())?;
        if !role.can_manage_channel() {
            return Err(DataTransferError::AccessDenied);
        }
        let next_tier = request
            .delivery_class
            .unwrap_or(state.channel.delivery_class);
        let next_protocols = match request.allowed_protocols {
            Some(values) => {
                if values.is_empty() {
                    return Err(DataTransferError::InvalidRequest(
                        "allowedProtocols must not be empty".into(),
                    ));
                }
                let mut values = values;
                values.sort_by_key(|protocol| protocol.as_str());
                values.dedup();
                for protocol in &values {
                    protocol.validate_for_tier(next_tier)?;
                }
                values
            }
            None => {
                if request.delivery_class.is_some() {
                    let mut existing = state.channel.allowed_protocols.clone();
                    existing.retain(|protocol| protocol.validate_for_tier(next_tier).is_ok());
                    if existing.is_empty() {
                        existing = next_tier.default_protocols();
                    }
                    existing
                } else {
                    state.channel.allowed_protocols.clone()
                }
            }
        };
        let next_metadata = request
            .metadata
            .as_ref()
            .cloned()
            .unwrap_or_else(|| state.channel.metadata.clone());
        validate_game_profile_metadata(
            &next_metadata,
            state.channel.mode,
            next_tier,
            &next_protocols,
        )?;
        if let Some(ttl_ms) = request.ttl_ms {
            if ttl_ms == 0 {
                return Err(DataTransferError::InvalidRequest(
                    "ttlMs must be greater than zero".into(),
                ));
            }
            state.channel.ttl_ms = ttl_ms;
        }
        if let Some(max_retained) = request.max_retained_messages {
            if max_retained == 0 {
                return Err(DataTransferError::InvalidRequest(
                    "maxRetainedMessages must be greater than zero".into(),
                ));
            }
            state.channel.max_retained_messages =
                max_retained.min(self.inner.config.max_queued_messages_per_channel);
            let retained_limit = state.channel.max_retained_messages;
            let metrics = self.inner.metrics_for(
                &caller.tenant_id,
                &caller.organization_id,
                &caller.principal_id,
            );
            trim_log(&mut state, metrics.as_ref(), retained_limit);
        }
        state.channel.delivery_class = next_tier;
        state.channel.allowed_protocols = next_protocols;
        if let Some(name) = request.name {
            state.channel.name = if name.trim().is_empty() {
                None
            } else {
                Some(name)
            };
        }
        if let Some(metadata) = request.metadata {
            state.channel.metadata = metadata;
        }
        state.channel.updated_at_ms = now_ms();
        let updated = state.channel.clone();
        drop(state);
        self.publish_cluster_channel_upsert(&updated);
        self.persist_snapshot_best_effort();
        Ok(updated)
    }

    pub fn delete_channel(
        &self,
        caller: &DataCaller,
        channel_id: &str,
    ) -> DataTransferResult<DataChannel> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        let cell = self.channel_cell(channel_id)?;
        let channel = {
            let state = lock_channel(cell.as_ref())?;
            self.verify_scope(&state.channel, caller)?;
            let role = member_role(&state.members, caller.principal_id.as_str())?;
            if !role.can_manage_channel() {
                return Err(DataTransferError::AccessDenied);
            }
            state.channel.clone()
        };
        let _direct_guard = match channel.direct_key.as_deref() {
            Some(key) => {
                let shard = direct_key_shard(key, self.inner.direct_channel_locks.len());
                Some(self.inner.direct_channel_locks[shard].lock().map_err(|_| {
                    DataTransferError::Internal(
                        "direct channel creation lock poisoned".into(),
                    )
                })?)
            }
            None => None,
        };
        self.inner.channels.remove(channel_id);
        if let Some(key) = channel.direct_key.as_deref() {
            self.inner.direct_channels.remove(key);
        }
        if let Some(counter) = self.inner.tenant_counts.get(channel.tenant_id.as_str())
            && let Ok(mut count) = counter.lock()
        {
            *count = count.saturating_sub(1);
        }
        self.inner.total_channels.fetch_sub(1, Ordering::Relaxed);
        self.inner
            .metrics_for(
                &caller.tenant_id,
                &caller.organization_id,
                &caller.principal_id,
            )
            .total_channels_deleted
            .fetch_add(1, Ordering::Relaxed);
        for mut entry in self.inner.links.iter_mut() {
            entry.value_mut().channels.remove(channel_id);
        }
        self.publish_cluster_event(DataTransferClusterEvent::ChannelDelete {
            origin_node_id: self.inner.node_id.clone(),
            channel_id: channel_id.to_owned(),
        });
        self.persist_snapshot_best_effort();
        Ok(channel)
    }

    pub fn list_channels(
        &self,
        caller: &DataCaller,
        cursor: Option<&str>,
        page_size: Option<usize>,
    ) -> DataTransferResult<ListChannelsOutcome> {
        validate_caller(caller)?;
        let page_size = page_size.unwrap_or(DEFAULT_PAGE_SIZE);
        if page_size == 0 || page_size > MAX_PAGE_SIZE {
            return Err(DataTransferError::InvalidRequest(format!(
                "pageSize must be between 1 and {MAX_PAGE_SIZE}"
            )));
        }
        let cursor_value = match cursor {
            Some(value) if !value.trim().is_empty() => Some(decode_channel_cursor(value)?),
            _ => None,
        };
        let mut rows: Vec<DataChannel> = Vec::new();
        for entry in self.inner.channels.iter() {
            let state = lock_channel(entry.value().as_ref())?;
            if state.channel.tenant_id != caller.tenant_id
                || state.channel.organization_id != caller.organization_id
            {
                continue;
            }
            if !state.members.contains_key(caller.principal_id.as_str()) {
                continue;
            }
            rows.push(state.channel.clone());
        }
        rows.sort_by(|left, right| {
            right
                .updated_at_ms
                .cmp(&left.updated_at_ms)
                .then_with(|| left.channel_id.cmp(&right.channel_id))
        });
        let filtered: Vec<DataChannel> = rows
            .into_iter()
            .filter(|channel| match &cursor_value {
                Some((cursor_updated_at, cursor_id)) => {
                    channel.updated_at_ms < *cursor_updated_at
                        || (channel.updated_at_ms == *cursor_updated_at
                            && channel.channel_id.as_str() > cursor_id.as_str())
                }
                None => true,
            })
            .collect();
        let has_more = filtered.len() > page_size;
        let items: Vec<DataChannel> = filtered.into_iter().take(page_size).collect();
        let next_cursor = if has_more {
            items
                .last()
                .map(|channel| encode_channel_cursor(channel.updated_at_ms, &channel.channel_id))
        } else {
            None
        };
        Ok(ListChannelsOutcome {
            items,
            next_cursor,
            has_more,
        })
    }

    pub fn add_member(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        principal_id: &str,
        principal_kind: &str,
        role: Option<DataMemberRole>,
    ) -> DataTransferResult<DataMember> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        validate_identifier("principalId", principal_id)?;
        let normalized_kind = if principal_kind.trim().is_empty() {
            "user"
        } else {
            principal_kind.trim()
        };
        validate_bounded_identifier(
            "principalKind",
            normalized_kind,
            MAX_PRINCIPAL_KIND_BYTES,
        )?;
        let cell = self.channel_cell(channel_id)?;
        let mut state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        let caller_role = state
            .members
            .get(caller.principal_id.as_str())
            .map(|member| member.role);
        let is_self = caller.principal_id == principal_id;
        let mode = state.channel.mode;
        if mode == DataChannelMode::Direct {
            if state.members.contains_key(principal_id) {
                return Err(DataTransferError::MemberAlreadyExists);
            }
            return Err(DataTransferError::InvalidChannelMode(
                "direct channels have a fixed two-member set",
            ));
        }
        let requested_role = match role {
            Some(DataMemberRole::Owner) => {
                return Err(DataTransferError::InvalidRequest(
                    "owner role cannot be assigned through member add".into(),
                ));
            }
            Some(value) => value,
            None => {
                if mode == DataChannelMode::Broadcast && is_self {
                    DataMemberRole::Subscriber
                } else {
                    DataMemberRole::Member
                }
            }
        };
        let caller_can_manage = caller_role.is_some_and(DataMemberRole::can_manage_members);
        let caller_is_owner = caller_role == Some(DataMemberRole::Owner);
        if !caller_can_manage {
            let allowed_self_join = is_self
                && mode == DataChannelMode::Broadcast
                && requested_role == DataMemberRole::Subscriber;
            if !allowed_self_join {
                return Err(DataTransferError::AccessDenied);
            }
        }
        if requested_role == DataMemberRole::Publisher && !caller_is_owner {
            return Err(DataTransferError::AccessDenied);
        }
        if let Some(existing) = state.members.get(principal_id) {
            if existing.role == DataMemberRole::Owner {
                return Err(DataTransferError::InvalidRequest(
                    "channel owner role cannot be changed".into(),
                ));
            }
            if !caller_can_manage || existing.role == requested_role {
                return Err(DataTransferError::MemberAlreadyExists);
            }
            if existing.role == DataMemberRole::Publisher && !caller_is_owner {
                return Err(DataTransferError::AccessDenied);
            }
            let previous = existing.clone();
            if let Some(entry) = state.members.get_mut(principal_id) {
                entry.role = requested_role;
            }
            state.channel.updated_at_ms = now_ms();
            let updated = state
                .members
                .get(principal_id)
                .cloned()
                .unwrap_or(previous);
            drop(state);
            self.publish_cluster_member_upsert(channel_id, &updated);
            self.persist_snapshot_best_effort();
            return Ok(updated);
        }
        let configured_limit = self.inner.config.max_members_for_mode(mode);
        let effective_limit = state.channel.max_members.min(configured_limit);
        if state.members.len() >= effective_limit {
            return Err(DataTransferError::CapacityExceeded(
                "channel member limit reached",
            ));
        }
        let member = DataMember {
            channel_id: channel_id.to_owned(),
            principal_id: principal_id.to_owned(),
            principal_kind: normalized_kind.to_owned(),
            role: requested_role,
            joined_at_ms: now_ms(),
        };
        state.members.insert(principal_id.to_owned(), member.clone());
        state.cursors.entry(principal_id.to_owned()).or_insert(0);
        state.channel.updated_at_ms = now_ms();
        drop(state);
        self.publish_cluster_member_upsert(channel_id, &member);
        self.persist_snapshot_best_effort();
        Ok(member)
    }

    pub fn remove_member(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        principal_id: &str,
    ) -> DataTransferResult<DataMember> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        validate_identifier("principalId", principal_id)?;
        let cell = self.channel_cell(channel_id)?;
        let mut state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        let caller_role = member_role(&state.members, caller.principal_id.as_str())?;
        if state.channel.mode == DataChannelMode::Direct {
            return Err(DataTransferError::InvalidChannelMode(
                "direct channel membership is fixed; delete the channel instead",
            ));
        }
        let target = state
            .members
            .get(principal_id)
            .cloned()
            .ok_or(DataTransferError::MemberNotFound)?;
        let is_self = caller.principal_id == principal_id;
        if target.role == DataMemberRole::Owner {
            return Err(DataTransferError::InvalidRequest(
                "channel owner cannot be removed".into(),
            ));
        }
        if !is_self {
            if !caller_role.can_manage_members() {
                return Err(DataTransferError::AccessDenied);
            }
            if target.role == DataMemberRole::Publisher
                && caller_role != DataMemberRole::Owner
            {
                return Err(DataTransferError::AccessDenied);
            }
        }
        state.members.remove(principal_id);
        state.cursors.remove(principal_id);
        state.channel.updated_at_ms = now_ms();
        drop(state);
        self.publish_cluster_event(DataTransferClusterEvent::MemberDelete {
            origin_node_id: self.inner.node_id.clone(),
            channel_id: channel_id.to_owned(),
            principal_id: principal_id.to_owned(),
        });
        self.persist_snapshot_best_effort();
        Ok(target)
    }

    pub fn list_members(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        cursor: Option<&str>,
        page_size: Option<usize>,
    ) -> DataTransferResult<ListMembersOutcome> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        let page_size = page_size.unwrap_or(DEFAULT_PAGE_SIZE);
        if page_size == 0 || page_size > MAX_PAGE_SIZE {
            return Err(DataTransferError::InvalidRequest(format!(
                "pageSize must be between 1 and {MAX_PAGE_SIZE}"
            )));
        }
        let cursor_value = match cursor {
            Some(value) if !value.trim().is_empty() => Some(decode_member_cursor(value)?),
            _ => None,
        };
        let cell = self.channel_cell(channel_id)?;
        let state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        member_role(&state.members, caller.principal_id.as_str())?;
        let mut members: Vec<ChannelMemberView> = state
            .members
            .values()
            .map(|member| ChannelMemberView {
                channel_id: member.channel_id.clone(),
                principal_id: member.principal_id.clone(),
                principal_kind: member.principal_kind.clone(),
                role: member.role,
                joined_at_ms: member.joined_at_ms,
            })
            .collect();
        members.sort_by(|left, right| {
            role_rank(left.role)
                .cmp(&role_rank(right.role))
                .then_with(|| left.principal_id.cmp(&right.principal_id))
        });
        let filtered: Vec<ChannelMemberView> = members
            .into_iter()
            .filter(|member| match &cursor_value {
                Some((cursor_rank, cursor_principal)) => {
                    let rank = role_rank(member.role);
                    rank > *cursor_rank
                        || (rank == *cursor_rank
                            && member.principal_id.as_str() > cursor_principal.as_str())
                }
                None => true,
            })
            .collect();
        let has_more = filtered.len() > page_size;
        let items: Vec<ChannelMemberView> = filtered.into_iter().take(page_size).collect();
        let next_cursor = if has_more {
            items
                .last()
                .map(|member| encode_member_cursor(member.role, &member.principal_id))
        } else {
            None
        };
        Ok(ListMembersOutcome {
            items,
            next_cursor,
            has_more,
        })
    }

    pub fn publish(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        request: PublishRequest,
    ) -> DataTransferResult<PublishOutcome> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        if let Some(client_message_id) = request.client_message_id.as_deref() {
            validate_optional_string(
                "clientMessageId",
                client_message_id,
                MAX_CLIENT_MESSAGE_ID_BYTES,
            )?;
        }
        if let Some(exclude_device_id) = request.exclude_device_id.as_deref() {
            validate_bounded_identifier(
                "excludeDeviceId",
                exclude_device_id,
                MAX_PRINCIPAL_ID_BYTES,
            )?;
        }
        if request.payload.is_empty() {
            return Err(DataTransferError::InvalidRequest(
                "payload must not be empty".into(),
            ));
        }
        let cell = self.channel_cell(channel_id)?;
        let mut state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        let caller_role = member_role(&state.members, caller.principal_id.as_str())?;
        let channel_snapshot = state.channel.clone();
        let scope_metrics = self.inner.metrics_for(
            &caller.tenant_id,
            &caller.organization_id,
            &caller.principal_id,
        );
        if !caller_role.can_publish(channel_snapshot.mode) {
            return Err(DataTransferError::AccessDenied);
        }
        let tier = request
            .delivery_class
            .unwrap_or(channel_snapshot.delivery_class);
        let protocol = request
            .protocol
            .unwrap_or_else(|| tier.default_protocol());
        protocol.validate_for_tier(tier)?;
        if !channel_snapshot.allowed_protocols.contains(&protocol) {
            return Err(DataTransferError::InvalidRequest(
                "protocol is not allowed for this channel".into(),
            ));
        }
        let max_payload = channel_snapshot
            .max_payload_bytes
            .min(self.inner.config.max_payload_for_tier(tier))
            .min(self.inner.config.max_payload_bytes_cap);
        if request.payload.len() > max_payload {
            return Err(DataTransferError::PayloadTooLarge {
                max: max_payload,
                actual: request.payload.len(),
            });
        }
        let now = now_ms();
        let dedup_key = request.client_message_id.as_ref().map(|client_id| {
            format!("{}:{}", caller.principal_id, client_id)
        });
        if let Some(key) = dedup_key.as_deref()
            && let Some(existing_seq) = state.dedup.get(key).copied()
            && let Some(existing) = state.log.iter().find(|message| message.seq == existing_seq)
        {
            scope_metrics
                .total_duplicates
                .fetch_add(1, Ordering::Relaxed);
            return Ok(PublishOutcome {
                message: existing.clone(),
                duplicate: true,
                delivered_links: 0,
                dropped_links: 0,
                trimmed_messages: 0,
            });
        }

        let bucket_key = format!(
            "{}:{}:{}",
            caller.tenant_id, caller.organization_id, caller.principal_id
        );
        {
            if !self.inner.rate_buckets.contains_key(&bucket_key)
                && self.inner.rate_buckets.len()
                    >= self.inner.config.max_rate_limit_buckets
            {
                self.evict_rate_limit_buckets();
            }
            let mut bucket = self
                .inner
                .rate_buckets
                .entry(bucket_key)
                .or_insert_with(|| {
                    TokenBucket::new(
                        self.inner.config.publish_rate_per_second,
                        self.inner.config.publish_burst,
                    )
                });
            if let Err(retry_after_ms) = bucket.try_acquire(Instant::now()) {
                scope_metrics
                    .total_rate_limited
                    .fetch_add(1, Ordering::Relaxed);
                return Err(DataTransferError::RateLimited { retry_after_ms });
            }
        }

        let content_type = request
            .content_type
            .clone()
            .unwrap_or_else(|| "application/octet-stream".to_owned());
        if content_type.len() > MAX_CONTENT_TYPE_BYTES {
            return Err(DataTransferError::InvalidRequest(format!(
                "contentType exceeds {MAX_CONTENT_TYPE_BYTES} bytes"
            )));
        }
        if content_type.trim().is_empty() {
            return Err(DataTransferError::InvalidRequest(
                "contentType must not be empty".into(),
            ));
        }
        let ttl_ms = request
            .ttl_ms
            .unwrap_or(channel_snapshot.ttl_ms)
            .max(1);
        let expires_at_ms = Some(now.saturating_add(ttl_ms));
        let seq = state.seq.saturating_add(1);
        state.seq = seq;
        let message = DataMessage {
            message_id: generate_id("dmsg"),
            channel_id: channel_id.to_owned(),
            tenant_id: channel_snapshot.tenant_id.clone(),
            organization_id: channel_snapshot.organization_id.clone(),
            seq,
            sender_principal_id: caller.principal_id.clone(),
            sender_principal_kind: caller.principal_kind.clone(),
            sender_device_id: caller.device_id.clone(),
            client_message_id: request.client_message_id.clone(),
            delivery_class: tier,
            protocol,
            priority: request.priority.unwrap_or(0).min(MAX_PRIORITY),
            content_type,
            checksum: payload_checksum(request.payload.as_slice()),
            payload: request.payload,
            created_at_ms: now,
            expires_at_ms,
        };

        state.log.push_back(message.clone());
        if let Some(key) = dedup_key {
            if !state.dedup.contains_key(key.as_str()) {
                state.dedup_order.push_back(key.clone());
            }
            state.dedup.insert(key, seq);
            while state.dedup_order.len() > self.inner.config.max_dedup_entries_per_channel {
                if let Some(oldest) = state.dedup_order.pop_front() {
                    state.dedup.remove(oldest.as_str());
                }
            }
        }
        let trimmed_messages = trim_log(
            &mut state,
            scope_metrics.as_ref(),
            channel_snapshot.max_retained_messages,
        );
        self.prune_expired_front(&mut state, now, scope_metrics.as_ref());

        let shared_message = Arc::new(message.clone());
        let mut delivered_links = 0usize;
        let mut dropped_links = 0usize;
        let mut dead_subscribers = Vec::new();
        // Iterate only the subscribers of this channel. The channel lock is
        // still held while enqueueing so ordered tiers preserve per-channel
        // delivery order; the cost is O(subscribers) rather than O(all links).
        for (link_key, weak_shared) in state.subscribers.iter() {
            if request
                .exclude_device_id
                .as_deref()
                .is_some_and(|excluded| {
                    link_key.device_id == excluded
                        && link_key.principal_id == caller.principal_id
                })
            {
                continue;
            }
            if !state.members.contains_key(link_key.principal_id.as_str()) {
                continue;
            }
            let Some(link_shared) = weak_shared.upgrade() else {
                dead_subscribers.push(link_key.clone());
                continue;
            };
            let delivery = DataDelivery {
                message: Arc::clone(&shared_message),
                channel_mode: channel_snapshot.mode,
            };
            match enqueue_shared(link_shared.as_ref(), tier, delivery) {
                LinkEnqueueOutcome::Accepted => {
                    delivered_links += 1;
                    scope_metrics
                        .total_deliveries
                        .fetch_add(1, Ordering::Relaxed);
                }
                LinkEnqueueOutcome::AcceptedWithDrop => {
                    delivered_links += 1;
                    dropped_links += 1;
                    scope_metrics
                        .total_deliveries
                        .fetch_add(1, Ordering::Relaxed);
                    scope_metrics
                        .total_realtime_dropped
                        .fetch_add(1, Ordering::Relaxed);
                }
                LinkEnqueueOutcome::Dropped => {
                    dropped_links += 1;
                    if tier == DataDeliveryTier::Realtime {
                        scope_metrics
                            .total_realtime_dropped
                            .fetch_add(1, Ordering::Relaxed);
                    } else {
                        scope_metrics
                            .total_backpressure_dropped
                            .fetch_add(1, Ordering::Relaxed);
                    }
                }
                LinkEnqueueOutcome::Closed => {}
            }
        }
        for link_key in dead_subscribers {
            state.subscribers.remove(&link_key);
        }
        scope_metrics
            .total_messages_published
            .fetch_add(1, Ordering::Relaxed);
        scope_metrics
            .total_message_bytes
            .fetch_add(message.payload.len() as u64, Ordering::Relaxed);
        let outcome = PublishOutcome {
            message: message.clone(),
            duplicate: false,
            delivered_links,
            dropped_links,
            trimmed_messages,
        };
        drop(state);
        self.publish_cluster_event(DataTransferClusterEvent::Message {
            origin_node_id: self.inner.node_id.clone(),
            message,
        });
        self.persist_snapshot_best_effort();
        Ok(outcome)
    }

    pub fn pull_messages(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        after_seq: Option<u64>,
        limit: Option<usize>,
    ) -> DataTransferResult<PullOutcome> {
        self.pull_messages_with_budget(caller, channel_id, after_seq, limit, None)
    }

    /// Pulls retained messages with an optional upper bound on the estimated
    /// JSON/base64 wire size of the returned window. When the next message would
    /// overflow the budget, the page ends early with `has_more = true`. If a
    /// single message alone exceeds the budget on an empty page, the call fails
    /// with `PayloadTooLarge` so bounded stream transports can direct the caller
    /// to the HTTP pull path instead of breaking the connection.
    pub fn pull_messages_with_budget(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        after_seq: Option<u64>,
        limit: Option<usize>,
        max_window_bytes: Option<usize>,
    ) -> DataTransferResult<PullOutcome> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        let limit = limit.unwrap_or(DEFAULT_PAGE_SIZE);
        if limit == 0 || limit > MAX_PAGE_SIZE {
            return Err(DataTransferError::InvalidRequest(format!(
                "limit must be between 1 and {MAX_PAGE_SIZE}"
            )));
        }
        if max_window_bytes == Some(0) {
            return Err(DataTransferError::InvalidRequest(
                "maxWindowBytes must be greater than zero".into(),
            ));
        }
        let cell = self.channel_cell(channel_id)?;
        let state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        member_role(&state.members, caller.principal_id.as_str())?;
        let acked_seq = acked_seq_for(&state, caller.principal_id.as_str());
        let cursor = after_seq.unwrap_or(acked_seq);
        let now = now_ms();
        let mut items = Vec::new();
        let mut last_scanned = cursor;
        let mut has_more = false;
        let mut window_bytes = 0usize;
        for message in state.log.iter() {
            if message.seq <= cursor {
                continue;
            }
            if message
                .expires_at_ms
                .is_some_and(|expires_at| expires_at <= now)
            {
                last_scanned = last_scanned.max(message.seq);
                continue;
            }
            if items.len() >= limit {
                has_more = true;
                break;
            }
            if let Some(max_window_bytes) = max_window_bytes {
                let cost = estimated_wire_message_bytes(message);
                if cost > max_window_bytes {
                    if items.is_empty() {
                        return Err(DataTransferError::PayloadTooLarge {
                            max: max_window_bytes,
                            actual: cost,
                        });
                    }
                    has_more = true;
                    break;
                }
                if window_bytes.saturating_add(cost) > max_window_bytes {
                    has_more = true;
                    break;
                }
                window_bytes = window_bytes.saturating_add(cost);
            }
            last_scanned = last_scanned.max(message.seq);
            items.push(message.clone());
        }
        let next_after_seq = if items.is_empty() && !has_more {
            state.seq.max(cursor)
        } else {
            last_scanned.max(cursor)
        };
        Ok(PullOutcome {
            channel_id: channel_id.to_owned(),
            items,
            next_after_seq,
            has_more,
            trimmed_through_seq: state.trimmed_through_seq,
            acked_seq: acked_seq_for(&state, caller.principal_id.as_str()),
        })
    }

    pub fn ack(
        &self,
        caller: &DataCaller,
        channel_id: &str,
        acked_seq: u64,
    ) -> DataTransferResult<(u64, u64)> {
        validate_caller(caller)?;
        validate_identifier("channelId", channel_id)?;
        let cell = self.channel_cell(channel_id)?;
        let mut state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        member_role(&state.members, caller.principal_id.as_str())?;
        let bounded = acked_seq.min(state.seq);
        let entry = state
            .cursors
            .entry(caller.principal_id.clone())
            .or_insert(0);
        if bounded > *entry {
            *entry = bounded;
        }
        let result = (*entry, state.trimmed_through_seq);
        drop(state);
        self.publish_cluster_event(DataTransferClusterEvent::Ack {
            origin_node_id: self.inner.node_id.clone(),
            channel_id: channel_id.to_owned(),
            principal_id: caller.principal_id.clone(),
            acked_seq: result.0,
        });
        self.persist_snapshot_best_effort();
        Ok(result)
    }

    /// Applies a data-channel replication event received from another node.
    ///
    /// Events originating on this node are ignored so the local write path can
    /// broadcast without echoing. Messages are appended once by sequence number
    /// and immediately fanned out to local subscribers on the channel, so a
    /// player connected to any gateway node receives frames published through a
    /// different node.
    pub fn apply_cluster_event(
        &self,
        event: DataTransferClusterEvent,
    ) -> DataTransferResult<()> {
        if event.origin_node_id() == self.inner.node_id {
            return Ok(());
        }
        match event {
            DataTransferClusterEvent::ChannelUpsert { channel, .. } => {
                let channel_id = channel.channel_id.clone();
                if let Some(cell) = self
                    .inner
                    .channels
                    .get(channel_id.as_str())
                    .map(|entry| Arc::clone(entry.value()))
                {
                    let mut state = lock_channel(cell.as_ref())?;
                    if channel.updated_at_ms >= state.channel.updated_at_ms {
                        state.channel = channel;
                    }
                    drop(state);
                } else {
                    let tenant_counter = self
                        .inner
                        .tenant_counts
                        .entry(channel.tenant_id.clone())
                        .or_insert_with(|| Arc::new(Mutex::new(0)))
                        .clone();
                    if let Ok(mut count) = tenant_counter.lock() {
                        *count += 1;
                    }
                    self.inner.total_channels.fetch_add(1, Ordering::Relaxed);
                    if let Some(key) = channel.direct_key.clone() {
                        self.inner
                            .direct_channels
                            .insert(key, channel_id.clone());
                    }
                    let cell = Arc::new(ChannelCell {
                        state: Mutex::new(ChannelState {
                            channel,
                            members: HashMap::new(),
                            subscribers: HashMap::new(),
                            seq: 0,
                            log: VecDeque::new(),
                            dedup: HashMap::new(),
                            dedup_order: VecDeque::new(),
                            cursors: HashMap::new(),
                            trimmed_through_seq: 0,
                        }),
                    });
                    self.inner.channels.insert(channel_id, cell);
                }
            }
            DataTransferClusterEvent::ChannelDelete { channel_id, .. } => {
                if let Some((_, cell)) = self.inner.channels.remove(channel_id.as_str()) {
                    let removed = {
                        let state = lock_channel(cell.as_ref())?;
                        (
                            state.channel.direct_key.clone(),
                            state.channel.tenant_id.clone(),
                        )
                    };
                    if let Some(key) = removed.0.as_deref() {
                        self.inner.direct_channels.remove(key);
                    }
                    self.inner.total_channels.fetch_sub(1, Ordering::Relaxed);
                    if let Some(counter) = self.inner.tenant_counts.get(removed.1.as_str())
                        && let Ok(mut count) = counter.lock()
                    {
                        *count = count.saturating_sub(1);
                    }
                    for mut entry in self.inner.links.iter_mut() {
                        entry.value_mut().channels.remove(channel_id.as_str());
                    }
                }
            }
            DataTransferClusterEvent::MemberUpsert {
                channel_id, member, ..
            } => {
                if let Ok(cell) = self.channel_cell(channel_id.as_str()) {
                    let mut state = lock_channel(cell.as_ref())?;
                    if member.channel_id == channel_id {
                        let principal_id = member.principal_id.clone();
                        state.members.insert(principal_id.clone(), member);
                        state.cursors.entry(principal_id).or_insert(0);
                    }
                }
            }
            DataTransferClusterEvent::MemberDelete {
                channel_id,
                principal_id,
                ..
            } => {
                if let Ok(cell) = self.channel_cell(channel_id.as_str()) {
                    let mut state = lock_channel(cell.as_ref())?;
                    state.members.remove(principal_id.as_str());
                    state.cursors.remove(principal_id.as_str());
                }
            }
            DataTransferClusterEvent::Message { message, .. } => {
                let Ok(cell) = self.channel_cell(message.channel_id.as_str()) else {
                    return Ok(());
                };
                let mut state = lock_channel(cell.as_ref())?;
                if message.seq > state.seq {
                    state.seq = message.seq;
                    let shared_message = Arc::new(message.clone());
                    let channel_mode = state.channel.mode;
                    let tier = message.delivery_class;
                    let max_retained = state.channel.max_retained_messages;
                    state.log.push_back(message.clone());
                    let scope_metrics = self.inner.metrics_for(
                        message.tenant_id.as_str(),
                        message.organization_id.as_str(),
                        message.sender_principal_id.as_str(),
                    );
                    trim_log(&mut state, scope_metrics.as_ref(), max_retained);
                    self.prune_expired_front(&mut state, now_ms(), scope_metrics.as_ref());
                    let mut dead_subscribers = Vec::new();
                    for (link_key, weak_shared) in state.subscribers.iter() {
                        if !state.members.contains_key(link_key.principal_id.as_str()) {
                            continue;
                        }
                        let Some(link_shared) = weak_shared.upgrade() else {
                            dead_subscribers.push(link_key.clone());
                            continue;
                        };
                        let delivery = DataDelivery {
                            message: Arc::clone(&shared_message),
                            channel_mode,
                        };
                        match enqueue_shared(link_shared.as_ref(), tier, delivery) {
                            LinkEnqueueOutcome::Accepted
                            | LinkEnqueueOutcome::AcceptedWithDrop => {
                                scope_metrics
                                    .total_deliveries
                                    .fetch_add(1, Ordering::Relaxed);
                            }
                            LinkEnqueueOutcome::Dropped => {
                                if tier == DataDeliveryTier::Realtime {
                                    scope_metrics
                                        .total_realtime_dropped
                                        .fetch_add(1, Ordering::Relaxed);
                                } else {
                                    scope_metrics
                                        .total_backpressure_dropped
                                        .fetch_add(1, Ordering::Relaxed);
                                }
                            }
                            LinkEnqueueOutcome::Closed => {}
                        }
                    }
                    for link_key in dead_subscribers {
                        state.subscribers.remove(&link_key);
                    }
                }
            }
            DataTransferClusterEvent::Ack {
                channel_id,
                principal_id,
                acked_seq,
                ..
            } => {
                if let Ok(cell) = self.channel_cell(channel_id.as_str()) {
                    let mut state = lock_channel(cell.as_ref())?;
                    let bounded = acked_seq.min(state.seq);
                    let entry = state.cursors.entry(principal_id).or_insert(0);
                    if bounded > *entry {
                        *entry = bounded;
                    }
                }
            }
        }
        self.persist_snapshot_best_effort();
        Ok(())
    }

    pub fn apply_cluster_event_json(&self, event_json: &str) -> DataTransferResult<()> {
        let event: DataTransferClusterEvent =
            serde_json::from_str(event_json).map_err(|error| {
                DataTransferError::InvalidRequest(format!(
                    "invalid data transfer cluster event: {error}"
                ))
            })?;
        self.apply_cluster_event(event)
    }

    pub fn register_link(
        &self,
        caller: &DataCaller,
        device_id: &str,
    ) -> DataTransferResult<(DataLinkRegistration, DataLinkReceiver)> {
        validate_caller(caller)?;
        validate_identifier("deviceId", device_id)?;
        let key = LinkKey::new(caller, device_id);
        let (sender, receiver) = create_link_queue(self.inner.config.link_queue_capacity);
        let generation = self
            .inner
            .next_link_generation
            .fetch_add(1, Ordering::Relaxed);
        self.inner.links.insert(
            key.clone(),
            LinkEntry {
                generation,
                sender,
                channels: HashSet::new(),
            },
        );
        let publish_uploads = Mutex::new(PublishUploadAssembler::new(
            16,
            128 * 1024,
            self.inner.config.max_payload_bytes_cap.max(4 * 1024 * 1024),
            Duration::from_secs(30),
        ));
        let registration = DataLinkRegistration {
            inner: Arc::new(LinkRegistrationInner {
                internal: Arc::clone(&self.inner),
                key,
                generation,
                publish_uploads,
            }),
        };
        Ok((registration, receiver))
    }

    pub fn refresh_link_subscriptions(
        &self,
        registration: &DataLinkRegistration,
        channel_ids: &[String],
    ) -> DataTransferResult<Vec<ChannelSubscriptionView>> {
        let key = &registration.inner.key;
        if channel_ids.len() > MAX_SUBSCRIBED_CHANNELS_PER_LINK {
            return Err(DataTransferError::InvalidRequest(format!(
                "channelIds exceeds {MAX_SUBSCRIBED_CHANNELS_PER_LINK} subscriptions per link"
            )));
        }
        let mut views = Vec::with_capacity(channel_ids.len());
        let mut validated = HashSet::new();
        for channel_id in channel_ids {
            validate_identifier("channelId", channel_id)?;
            let cell = self.channel_cell(channel_id)?;
            let state = lock_channel(cell.as_ref())?;
            self.verify_scope(&state.channel, &caller_from_link(key))?;
            member_role(&state.members, key.principal_id.as_str())?;
            if validated.insert(channel_id.clone()) {
                let acked = acked_seq_for(&state, key.principal_id.as_str());
                let latest = state.seq;
                let pending = state
                    .log
                    .iter()
                    .filter(|message| message.seq > acked)
                    .count() as u64;
                views.push(ChannelSubscriptionView {
                    channel_id: channel_id.clone(),
                    mode: state.channel.mode,
                    delivery_class: state.channel.delivery_class,
                    allowed_protocols: state.channel.allowed_protocols.clone(),
                    latest_seq: latest,
                    acked_seq: acked,
                    pending_count: pending,
                });
            }
        }
        let Some(mut entry) = self.inner.links.get_mut(key) else {
            return Err(DataTransferError::LinkNotFound);
        };
        if entry.generation != registration.inner.generation {
            return Err(DataTransferError::LinkNotFound);
        }
        let previous = std::mem::replace(&mut entry.channels, validated);
        let sender_shared = Arc::downgrade(&entry.sender.shared);
        let removed: Vec<String> = previous
            .difference(&entry.channels)
            .cloned()
            .collect();
        let added: Vec<String> = entry
            .channels
            .difference(&previous)
            .cloned()
            .collect();
        // Update the per-channel subscriber index while holding the link
        // entry. Publish only takes the channel lock, never the links map, so
        // the lock order is link -> channel everywhere and cannot deadlock.
        for channel_id in removed {
            if let Some(cell) = self.inner.channels.get(channel_id.as_str()) {
                let mut state = lock_channel(cell.value().as_ref())?;
                state.subscribers.remove(key);
            }
        }
        for channel_id in added {
            if let Some(cell) = self.inner.channels.get(channel_id.as_str()) {
                let mut state = lock_channel(cell.value().as_ref())?;
                state
                    .subscribers
                    .insert(key.clone(), sender_shared.clone());
            }
        }
        Ok(views)
    }

    pub fn stats(&self) -> DataTransferStats {
        let pending_messages: u64 = self
            .inner
            .channels
            .iter()
            .map(|entry| {
                entry
                    .value()
                    .state
                    .lock()
                    .map(|state| state.log.len() as u64)
                    .unwrap_or(0)
            })
            .sum();
        let mut stats = DataTransferStats {
            channel_count: self.inner.channels.len() as u64,
            active_link_count: self.inner.links.len() as u64,
            pending_messages,
            ..DataTransferStats::default()
        };
        for entry in self.inner.scope_metrics.iter() {
            accumulate_metrics(&mut stats, entry.value().as_ref());
        }
        stats
    }

    /// Returns runtime statistics scoped to the verified caller's tenant,
    /// organization, and principal membership. Cross-tenant, cross-organization,
    /// and other principals' activity is never included.
    pub fn stats_for_caller(
        &self,
        caller: &DataCaller,
    ) -> DataTransferResult<DataTransferStats> {
        validate_caller(caller)?;
        let mut stats = DataTransferStats::default();
        for entry in self.inner.channels.iter() {
            let state = lock_channel(entry.value().as_ref())?;
            if state.channel.tenant_id == caller.tenant_id
                && state.channel.organization_id == caller.organization_id
                && state.members.contains_key(caller.principal_id.as_str())
            {
                stats.channel_count += 1;
                stats.pending_messages += state.log.len() as u64;
            }
        }
        stats.active_link_count = self
            .inner
            .links
            .iter()
            .filter(|entry| {
                let key = entry.key();
                key.tenant_id == caller.tenant_id
                    && key.organization_id == caller.organization_id
                    && key.principal_id == caller.principal_id
            })
            .count() as u64;
        let key = (
            caller.tenant_id.clone(),
            caller.organization_id.clone(),
            caller.principal_id.clone(),
        );
        if let Some(metrics) = self.inner.scope_metrics.get(&key) {
            accumulate_metrics(&mut stats, metrics.as_ref());
        }
        Ok(stats)
    }

    /// Number of active per-principal publish rate-limit buckets.
    pub fn rate_limit_bucket_count(&self) -> usize {
        self.inner.rate_buckets.len()
    }

    /// Number of active per-caller cumulative metric scopes.
    pub fn metric_scope_count(&self) -> usize {
        self.inner.scope_metrics.len()
    }

    fn evict_rate_limit_buckets(&self) {
        let max_entries = self.inner.config.max_rate_limit_buckets.max(1);
        let remove_count = (max_entries / 10).max(1);
        let mut candidates: Vec<(String, Instant)> = self
            .inner
            .rate_buckets
            .iter()
            .map(|entry| (entry.key().clone(), entry.value().last_refill))
            .collect();
        candidates.sort_by_key(|(_, last_refill)| *last_refill);
        for (key, _) in candidates.into_iter().take(remove_count) {
            self.inner.rate_buckets.remove(&key);
        }
    }

    pub fn channel_latest_seq(
        &self,
        caller: &DataCaller,
        channel_id: &str,
    ) -> DataTransferResult<u64> {
        validate_caller(caller)?;
        let cell = self.channel_cell(channel_id)?;
        let state = lock_channel(cell.as_ref())?;
        self.verify_scope(&state.channel, caller)?;
        member_role(&state.members, caller.principal_id.as_str())?;
        Ok(state.seq)
    }

    fn channel_cell(&self, channel_id: &str) -> DataTransferResult<Arc<ChannelCell>> {
        self.inner
            .channels
            .get(channel_id)
            .map(|entry| Arc::clone(entry.value()))
            .ok_or(DataTransferError::ChannelNotFound)
    }

    fn verify_scope(&self, channel: &DataChannel, caller: &DataCaller) -> DataTransferResult<()> {
        if channel.tenant_id == caller.tenant_id
            && channel.organization_id == caller.organization_id
        {
            Ok(())
        } else {
            Err(DataTransferError::ChannelNotFound)
        }
    }

    fn prune_expired_front(
        &self,
        state: &mut ChannelState,
        now: u64,
        metrics: &Metrics,
    ) {
        while let Some(front) = state.log.front() {
            if front
                .expires_at_ms
                .is_some_and(|expires_at| expires_at <= now)
            {
                if let Some(removed) = state.log.pop_front() {
                    state.trimmed_through_seq = state.trimmed_through_seq.max(removed.seq);
                    metrics
                        .total_trimmed_messages
                        .fetch_add(1, Ordering::Relaxed);
                }
            } else {
                break;
            }
        }
    }
}

impl DataTransferRuntimeInner {
    fn unregister_link(&self, key: LinkKey, generation: u64) {
        let remove = self
            .links
            .get(&key)
            .is_some_and(|entry| entry.generation == generation);
        if !remove {
            return;
        }
        let Some((_, entry)) = self.links.remove(&key) else {
            return;
        };
        for channel_id in entry.channels {
            if let Some(cell) = self.channels.get(channel_id.as_str()) {
                if let Ok(mut state) = cell.state.lock() {
                    state.subscribers.remove(&key);
                }
            }
        }
    }
}

fn caller_from_link(key: &LinkKey) -> DataCaller {
    DataCaller::new(
        key.tenant_id.clone(),
        key.organization_id.clone(),
        key.principal_id.clone(),
        key.principal_kind.clone(),
    )
    .with_device(key.device_id.clone())
}

fn lock_channel(cell: &ChannelCell) -> DataTransferResult<MutexGuard<'_, ChannelState>> {
    cell.state
        .lock()
        .map_err(|_| DataTransferError::Internal("data channel state lock poisoned".into()))
}

fn member_role(
    members: &HashMap<String, DataMember>,
    principal_id: &str,
) -> DataTransferResult<DataMemberRole> {
    members
        .get(principal_id)
        .map(|member| member.role)
        .ok_or(DataTransferError::AccessDenied)
}

fn acked_seq_for(state: &ChannelState, principal_id: &str) -> u64 {
    let cursor = state
        .cursors
        .get(principal_id)
        .copied()
        .unwrap_or(0);
    cursor.max(state.trimmed_through_seq).min(state.seq)
}

fn role_rank(role: DataMemberRole) -> u8 {
    match role {
        DataMemberRole::Owner => 0,
        DataMemberRole::Publisher => 1,
        DataMemberRole::Member => 2,
        DataMemberRole::Subscriber => 3,
    }
}

fn estimated_wire_message_bytes(message: &DataMessage) -> usize {
    // Base64 expansion plus a conservative per-item metadata budget.
    4usize
        .saturating_mul(message.payload.len().div_ceil(3))
        .saturating_add(1_024)
}

fn accumulate_metrics(stats: &mut DataTransferStats, metrics: &Metrics) {
    stats.total_channels_created += metrics.total_channels_created.load(Ordering::Relaxed);
    stats.total_channels_deleted += metrics.total_channels_deleted.load(Ordering::Relaxed);
    stats.total_messages_published +=
        metrics.total_messages_published.load(Ordering::Relaxed);
    stats.total_message_bytes += metrics.total_message_bytes.load(Ordering::Relaxed);
    stats.total_deliveries += metrics.total_deliveries.load(Ordering::Relaxed);
    stats.total_realtime_dropped += metrics.total_realtime_dropped.load(Ordering::Relaxed);
    stats.total_backpressure_dropped +=
        metrics.total_backpressure_dropped.load(Ordering::Relaxed);
    stats.total_rate_limited += metrics.total_rate_limited.load(Ordering::Relaxed);
    stats.total_duplicates += metrics.total_duplicates.load(Ordering::Relaxed);
    stats.total_trimmed_messages +=
        metrics.total_trimmed_messages.load(Ordering::Relaxed);
}

fn trim_log(state: &mut ChannelState, metrics: &Metrics, max_retained: usize) -> usize {
    let mut trimmed = 0usize;
    while state.log.len() > max_retained {
        if let Some(removed) = state.log.pop_front() {
            state.trimmed_through_seq = state.trimmed_through_seq.max(removed.seq);
            trimmed += 1;
            metrics
                .total_trimmed_messages
                .fetch_add(1, Ordering::Relaxed);
        } else {
            break;
        }
    }
    trimmed
}

fn validate_caller(caller: &DataCaller) -> DataTransferResult<()> {
    validate_identifier("tenantId", caller.tenant_id.as_str())?;
    validate_identifier("principalId", caller.principal_id.as_str())?;
    if caller.organization_id.trim().is_empty() {
        return Err(DataTransferError::InvalidRequest(
            "organizationId must not be empty".into(),
        ));
    }
    validate_bounded_identifier(
        "principalKind",
        caller.principal_kind.as_str(),
        MAX_PRINCIPAL_KIND_BYTES,
    )?;
    Ok(())
}

fn validate_identifier(field: &str, value: &str) -> DataTransferResult<()> {
    validate_bounded_identifier(field, value, MAX_PRINCIPAL_ID_BYTES)
}

fn validate_bounded_identifier(
    field: &str,
    value: &str,
    max_bytes: usize,
) -> DataTransferResult<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > max_bytes {
        return Err(DataTransferError::InvalidRequest(format!(
            "{field} must contain 1 to {max_bytes} bytes"
        )));
    }
    if trimmed.chars().any(|ch| ch.is_control()) {
        return Err(DataTransferError::InvalidRequest(format!(
            "{field} must not contain control characters"
        )));
    }
    Ok(())
}

fn validate_optional_string(field: &str, value: &str, max_bytes: usize) -> DataTransferResult<()> {
    if value.len() > max_bytes {
        return Err(DataTransferError::InvalidRequest(format!(
            "{field} exceeds {max_bytes} bytes"
        )));
    }
    if value.chars().any(|ch| ch.is_control()) {
        return Err(DataTransferError::InvalidRequest(format!(
            "{field} must not contain control characters"
        )));
    }
    Ok(())
}

const METADATA_KEY_GAME_KEY: &str = "sdkwork.game.key";
const METADATA_KEY_SCENARIO: &str = "sdkwork.data.scenario";
const METADATA_KEY_SCHEMA: &str = "sdkwork.data.schema";
const METADATA_KEY_SCHEMA_VERSION: &str = "sdkwork.data.schemaVersion";
const MAX_GAME_KEY_BYTES: usize = 64;
const MAX_DATA_SCHEMA_BYTES: usize = 128;

fn validate_profile_token(field: &str, value: &str, max_bytes: usize) -> DataTransferResult<()> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > max_bytes {
        return Err(DataTransferError::InvalidRequest(format!(
            "{field} must contain 1 to {max_bytes} bytes"
        )));
    }
    if !trimmed
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(DataTransferError::InvalidRequest(format!(
            "{field} must use lowercase letters, digits, '.', '_' or '-'"
        )));
    }
    if !trimmed
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    {
        return Err(DataTransferError::InvalidRequest(format!(
            "{field} must start with a lowercase letter or digit"
        )));
    }
    Ok(())
}

fn validate_game_profile_metadata(
    metadata: &BTreeMap<String, String>,
    mode: DataChannelMode,
    tier: DataDeliveryTier,
    protocols: &[DataTransportProtocol],
) -> DataTransferResult<()> {
    if let Some(game_key) = metadata.get(METADATA_KEY_GAME_KEY) {
        validate_profile_token(METADATA_KEY_GAME_KEY, game_key, MAX_GAME_KEY_BYTES)?;
    }
    if let Some(schema) = metadata.get(METADATA_KEY_SCHEMA) {
        validate_profile_token(METADATA_KEY_SCHEMA, schema, MAX_DATA_SCHEMA_BYTES)?;
    }
    if let Some(version) = metadata.get(METADATA_KEY_SCHEMA_VERSION) {
        let parsed = version.trim().parse::<u32>().map_err(|_| {
            DataTransferError::InvalidRequest(
                "sdkwork.data.schemaVersion must be a positive integer".into(),
            )
        })?;
        if parsed == 0 {
            return Err(DataTransferError::InvalidRequest(
                "sdkwork.data.schemaVersion must be a positive integer".into(),
            ));
        }
    }
    let Some(scenario) = metadata.get(METADATA_KEY_SCENARIO) else {
        return Ok(());
    };
    let scenario = scenario.trim();
    match scenario {
        "realtime-state" => {
            if tier != DataDeliveryTier::Realtime {
                return Err(DataTransferError::InvalidRequest(
                    "scenario realtime-state requires deliveryClass realtime".into(),
                ));
            }
            if protocols
                .iter()
                .any(|protocol| *protocol == DataTransportProtocol::Http)
            {
                return Err(DataTransferError::InvalidRequest(
                    "scenario realtime-state cannot allow the HTTP pull protocol".into(),
                ));
            }
        }
        "reliable-event" => {
            if tier != DataDeliveryTier::Standard {
                return Err(DataTransferError::InvalidRequest(
                    "scenario reliable-event requires deliveryClass standard".into(),
                ));
            }
        }
        "bulk-snapshot" => {
            if tier != DataDeliveryTier::Bulk {
                return Err(DataTransferError::InvalidRequest(
                    "scenario bulk-snapshot requires deliveryClass bulk".into(),
                ));
            }
        }
        "broadcast-announcement" => {
            if mode != DataChannelMode::Broadcast {
                return Err(DataTransferError::InvalidRequest(
                    "scenario broadcast-announcement requires a broadcast channel".into(),
                ));
            }
            if tier != DataDeliveryTier::Standard {
                return Err(DataTransferError::InvalidRequest(
                    "scenario broadcast-announcement requires deliveryClass standard".into(),
                ));
            }
        }
        other => {
            return Err(DataTransferError::InvalidRequest(format!(
                "unsupported sdkwork.data.scenario: {other}"
            )));
        }
    }
    Ok(())
}

fn validate_metadata(metadata: &BTreeMap<String, String>) -> DataTransferResult<()> {
    if metadata.len() > MAX_METADATA_ENTRIES {
        return Err(DataTransferError::InvalidRequest(format!(
            "metadata exceeds {MAX_METADATA_ENTRIES} entries"
        )));
    }
    for (key, value) in metadata {
        if key.is_empty() || key.len() > MAX_METADATA_KEY_BYTES {
            return Err(DataTransferError::InvalidRequest(format!(
                "metadata key must contain 1 to {MAX_METADATA_KEY_BYTES} bytes"
            )));
        }
        if value.len() > MAX_METADATA_VALUE_BYTES {
            return Err(DataTransferError::InvalidRequest(format!(
                "metadata value exceeds {MAX_METADATA_VALUE_BYTES} bytes"
            )));
        }
    }
    Ok(())
}

fn direct_key_shard(key: &str, shard_count: usize) -> usize {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in key.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    (hash as usize) % shard_count.max(1)
}

fn encode_member_cursor(role: DataMemberRole, principal_id: &str) -> String {
    let raw = format!("{}:{}", role_rank(role), principal_id);
    format!("dm1.{}", base64url_encode(raw.as_bytes()))
}

fn decode_member_cursor(cursor: &str) -> DataTransferResult<(u8, String)> {
    let encoded = cursor.strip_prefix("dm1.").ok_or_else(|| {
        DataTransferError::InvalidRequest("cursor is not a data member cursor".into())
    })?;
    let bytes = base64url_decode(encoded).ok_or_else(|| {
        DataTransferError::InvalidRequest("cursor encoding is invalid".into())
    })?;
    let raw = String::from_utf8(bytes)
        .map_err(|_| DataTransferError::InvalidRequest("cursor must be utf-8".into()))?;
    let (rank_raw, principal_id) = raw
        .split_once(':')
        .ok_or_else(|| DataTransferError::InvalidRequest("cursor is malformed".into()))?;
    let rank = rank_raw
        .parse::<u8>()
        .map_err(|_| DataTransferError::InvalidRequest("cursor role rank is invalid".into()))?;
    if rank > role_rank(DataMemberRole::Subscriber) || principal_id.trim().is_empty() {
        return Err(DataTransferError::InvalidRequest(
            "cursor member identity is invalid".into(),
        ));
    }
    Ok((rank, principal_id.to_owned()))
}

fn encode_channel_cursor(updated_at_ms: u64, channel_id: &str) -> String {
    let raw = format!("{updated_at_ms}:{channel_id}");
    format!("dc1.{}", base64url_encode(raw.as_bytes()))
}

fn decode_channel_cursor(cursor: &str) -> DataTransferResult<(u64, String)> {
    let encoded = cursor.strip_prefix("dc1.").ok_or_else(|| {
        DataTransferError::InvalidRequest("cursor is not a data channel cursor".into())
    })?;
    let bytes = base64url_decode(encoded).ok_or_else(|| {
        DataTransferError::InvalidRequest("cursor encoding is invalid".into())
    })?;
    let raw = String::from_utf8(bytes)
        .map_err(|_| DataTransferError::InvalidRequest("cursor must be utf-8".into()))?;
    let (updated_raw, channel_id) = raw
        .split_once(':')
        .ok_or_else(|| DataTransferError::InvalidRequest("cursor is malformed".into()))?;
    let updated_at_ms = updated_raw
        .parse::<u64>()
        .map_err(|_| DataTransferError::InvalidRequest("cursor timestamp is invalid".into()))?;
    if channel_id.trim().is_empty() {
        return Err(DataTransferError::InvalidRequest(
            "cursor channel id is invalid".into(),
        ));
    }
    Ok((updated_at_ms, channel_id.to_owned()))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

fn generate_id(prefix: &str) -> String {
    let random_high = rand::random::<u64>();
    let random_low = rand::random::<u64>();
    format!("{prefix}_{random_high:016x}{random_low:016x}")
}
