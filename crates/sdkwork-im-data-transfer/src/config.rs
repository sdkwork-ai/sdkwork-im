use crate::model::DataDeliveryTier;

/// Runtime tuning for the data transfer engine. All limits have conservative
/// production defaults and can be overridden through environment variables in
/// deployment configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct DataTransferConfig {
    pub max_channels_per_tenant: usize,
    pub max_total_channels: usize,
    pub max_payload_bytes_realtime: usize,
    pub max_payload_bytes_standard: usize,
    pub max_payload_bytes_bulk: usize,
    pub default_ttl_ms_realtime: u64,
    pub default_ttl_ms_standard: u64,
    pub default_ttl_ms_bulk: u64,
    pub default_retained_messages_realtime: usize,
    pub default_retained_messages_standard: usize,
    pub default_retained_messages_bulk: usize,
    pub max_members_direct: usize,
    pub max_members_group: usize,
    pub max_members_broadcast: usize,
    pub max_payload_bytes_cap: usize,
    pub publish_rate_per_second: f64,
    pub publish_burst: f64,
    pub link_queue_capacity: usize,
    pub max_fragments_per_message: usize,
    pub udp_fragment_payload_bytes: usize,
    pub max_dedup_entries_per_channel: usize,
    pub max_queued_messages_per_channel: usize,
    pub max_rate_limit_buckets: usize,
    pub max_metric_scopes: usize,
}

impl Default for DataTransferConfig {
    fn default() -> Self {
        Self {
            max_channels_per_tenant: 10_000,
            max_total_channels: 200_000,
            max_payload_bytes_realtime: 32 * 1024,
            max_payload_bytes_standard: 1024 * 1024,
            max_payload_bytes_bulk: 4 * 1024 * 1024,
            default_ttl_ms_realtime: 5_000,
            default_ttl_ms_standard: 60 * 60 * 1000,
            default_ttl_ms_bulk: 24 * 60 * 60 * 1000,
            default_retained_messages_realtime: 256,
            default_retained_messages_standard: 2_000,
            default_retained_messages_bulk: 2_000,
            max_members_direct: 2,
            max_members_group: 1_000,
            max_members_broadcast: 10_000,
            max_payload_bytes_cap: 8 * 1024 * 1024,
            publish_rate_per_second: 500.0,
            publish_burst: 1_000.0,
            link_queue_capacity: 512,
            max_fragments_per_message: 1_024,
            udp_fragment_payload_bytes: 1_024,
            max_dedup_entries_per_channel: 4_096,
            max_queued_messages_per_channel: 8_192,
            max_rate_limit_buckets: 50_000,
            max_metric_scopes: 50_000,
        }
    }
}

impl DataTransferConfig {
    pub fn from_env() -> Self {
        let mut config = Self::default();
        config.max_channels_per_tenant = env_usize(
            "SDKWORK_IM_DATA_MAX_CHANNELS_PER_TENANT",
            config.max_channels_per_tenant,
        );
        config.max_total_channels =
            env_usize("SDKWORK_IM_DATA_MAX_TOTAL_CHANNELS", config.max_total_channels);
        config.max_payload_bytes_realtime = env_usize(
            "SDKWORK_IM_DATA_MAX_PAYLOAD_BYTES_REALTIME",
            config.max_payload_bytes_realtime,
        );
        config.max_payload_bytes_standard = env_usize(
            "SDKWORK_IM_DATA_MAX_PAYLOAD_BYTES_STANDARD",
            config.max_payload_bytes_standard,
        );
        config.max_payload_bytes_bulk = env_usize(
            "SDKWORK_IM_DATA_MAX_PAYLOAD_BYTES_BULK",
            config.max_payload_bytes_bulk,
        );
        config.default_ttl_ms_realtime =
            env_u64("SDKWORK_IM_DATA_TTL_MS_REALTIME", config.default_ttl_ms_realtime);
        config.default_ttl_ms_standard =
            env_u64("SDKWORK_IM_DATA_TTL_MS_STANDARD", config.default_ttl_ms_standard);
        config.default_ttl_ms_bulk =
            env_u64("SDKWORK_IM_DATA_TTL_MS_BULK", config.default_ttl_ms_bulk);
        config.default_retained_messages_realtime = env_usize(
            "SDKWORK_IM_DATA_RETAINED_REALTIME",
            config.default_retained_messages_realtime,
        );
        config.default_retained_messages_standard = env_usize(
            "SDKWORK_IM_DATA_RETAINED_STANDARD",
            config.default_retained_messages_standard,
        );
        config.default_retained_messages_bulk = env_usize(
            "SDKWORK_IM_DATA_RETAINED_BULK",
            config.default_retained_messages_bulk,
        );
        config.max_members_direct =
            env_usize("SDKWORK_IM_DATA_MAX_MEMBERS_DIRECT", config.max_members_direct).max(2);
        config.max_members_group = env_usize(
            "SDKWORK_IM_DATA_MAX_MEMBERS_GROUP",
            config.max_members_group,
        );
        config.max_members_broadcast = env_usize(
            "SDKWORK_IM_DATA_MAX_MEMBERS_BROADCAST",
            config.max_members_broadcast,
        );
        config.publish_rate_per_second = env_f64(
            "SDKWORK_IM_DATA_PUBLISH_RATE_PER_SECOND",
            config.publish_rate_per_second,
        );
        config.publish_burst =
            env_f64("SDKWORK_IM_DATA_PUBLISH_BURST", config.publish_burst);
        config.link_queue_capacity = env_usize(
            "SDKWORK_IM_DATA_LINK_QUEUE_CAPACITY",
            config.link_queue_capacity,
        )
        .max(16);
        config.udp_fragment_payload_bytes = env_usize(
            "SDKWORK_IM_DATA_UDP_FRAGMENT_PAYLOAD_BYTES",
            config.udp_fragment_payload_bytes,
        )
        .clamp(256, 16 * 1024);
        config.max_rate_limit_buckets = env_usize(
            "SDKWORK_IM_DATA_MAX_RATE_LIMIT_BUCKETS",
            config.max_rate_limit_buckets,
        )
        .max(1);
        config.max_metric_scopes =
            env_usize("SDKWORK_IM_DATA_MAX_METRIC_SCOPES", config.max_metric_scopes).max(1);
        config
    }

    pub fn max_payload_for_tier(&self, tier: DataDeliveryTier) -> usize {
        match tier {
            DataDeliveryTier::Realtime => self.max_payload_bytes_realtime,
            DataDeliveryTier::Standard => self.max_payload_bytes_standard,
            DataDeliveryTier::Bulk => self.max_payload_bytes_bulk,
        }
    }

    pub fn default_ttl_for_tier(&self, tier: DataDeliveryTier) -> u64 {
        match tier {
            DataDeliveryTier::Realtime => self.default_ttl_ms_realtime,
            DataDeliveryTier::Standard => self.default_ttl_ms_standard,
            DataDeliveryTier::Bulk => self.default_ttl_ms_bulk,
        }
    }

    pub fn default_retained_for_tier(&self, tier: DataDeliveryTier) -> usize {
        match tier {
            DataDeliveryTier::Realtime => self.default_retained_messages_realtime,
            DataDeliveryTier::Standard => self.default_retained_messages_standard,
            DataDeliveryTier::Bulk => self.default_retained_messages_bulk,
        }
    }

    pub fn max_members_for_mode(&self, mode: crate::model::DataChannelMode) -> usize {
        match mode {
            crate::model::DataChannelMode::Direct => self.max_members_direct,
            crate::model::DataChannelMode::Group => self.max_members_group,
            crate::model::DataChannelMode::Broadcast => self.max_members_broadcast,
        }
    }
}

fn env_usize(key: &str, default: usize) -> usize {
    std::env::var(key)
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

fn env_f64(key: &str, default: f64) -> f64 {
    std::env::var(key)
        .ok()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(default)
}
