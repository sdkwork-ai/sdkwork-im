//! Massive-player fanout load probe for the game data transfer runtime.
//!
//! Usage:
//!   cargo run --release -p sdkwork-im-data-transfer --example massive_player_load -- [links] [messages]
//!
//! The probe registers `links` connected player links, subscribes every link to
//! one broadcast channel, then publishes `messages` frames and reports publish
//! latency percentiles and delivery counts as JSON.

use std::time::{Duration, Instant};

use sdkwork_im_data_transfer::model::{
    CreateChannelRequest, DataCaller, DataChannelMode, DataDeliveryTier, DataTransportProtocol,
    PublishRequest,
};
use sdkwork_im_data_transfer::{DataTransferConfig, DataTransferRuntime};

fn percentile(sorted: &[u64], percentile: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() as f64 - 1.0) * percentile).round() as usize;
    sorted[index.min(sorted.len() - 1)] as f64 / 1_000_000.0
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let links: usize = args
        .next()
        .as_deref()
        .unwrap_or("100000")
        .parse()
        .map_err(|error| format!("invalid links argument: {error}"))?;
    let messages: usize = args
        .next()
        .as_deref()
        .unwrap_or("10")
        .parse()
        .map_err(|error| format!("invalid messages argument: {error}"))?;

    let config = DataTransferConfig {
        publish_rate_per_second: 1_000_000.0,
        publish_burst: 1_000_000.0,
        link_queue_capacity: 512,
        max_members_broadcast: links.max(10_000),
        max_total_channels: 1_000,
        max_channels_per_tenant: 1_000,
        default_retained_messages_realtime: 256,
        max_queued_messages_per_channel: 1_024,
        ..DataTransferConfig::default()
    };
    let runtime = DataTransferRuntime::new(config);
    let owner = DataCaller::new("load-tenant", "0", "shard-owner", "user");
    let created = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("world-load-broadcast".into()),
                mode: DataChannelMode::Broadcast,
                delivery_class: Some(DataDeliveryTier::Realtime),
                allowed_protocols: Some(vec![DataTransportProtocol::WebSocket]),
                max_members: Some(links.max(10_000)),
                max_retained_messages: Some(256),
                ..CreateChannelRequest::default()
            },
        )
        .map_err(|error| format!("channel create failed: {error}"))?;
    let channel_id = created.channel.channel_id;

    let register_started = Instant::now();
    let mut link_registrations = Vec::with_capacity(links);
    for index in 0..links {
        let device_id = format!("player-{index}");
        let (registration, receiver) = runtime
            .register_link(&owner, device_id.as_str())
            .map_err(|error| format!("register link {index} failed: {error}"))?;
        link_registrations.push((registration, receiver));
    }
    let subscribe_started = Instant::now();
    let channel_ids = vec![channel_id.clone()];
    for (registration, _) in &link_registrations {
        runtime
            .refresh_link_subscriptions(registration, channel_ids.as_slice())
            .map_err(|error| format!("subscribe failed: {error}"))?;
    }
    let subscribe_elapsed = subscribe_started.elapsed();
    let register_elapsed = register_started.elapsed();

    let mut latencies_ns = Vec::with_capacity(messages);
    let publish_started = Instant::now();
    let mut delivered_links_total = 0usize;
    for index in 0..messages {
        let request = PublishRequest {
            client_message_id: Some(format!("load-msg-{index}")),
            delivery_class: Some(DataDeliveryTier::Realtime),
            protocol: Some(DataTransportProtocol::WebSocket),
            priority: Some(0),
            content_type: Some("application/json".into()),
            payload: br#"{"type":"world_emote","emoteId":"gg","seq":0}"#.to_vec(),
            ttl_ms: Some(5_000),
            exclude_device_id: None,
        };
        let started = Instant::now();
        let outcome = runtime
            .publish(&owner, channel_id.as_str(), request)
            .map_err(|error| format!("publish {index} failed: {error}"))?;
        latencies_ns.push(started.elapsed().as_nanos() as u64);
        delivered_links_total += outcome.delivered_links;
    }
    let publish_elapsed = publish_started.elapsed();
    latencies_ns.sort_unstable();
    let stats = runtime.stats();
    let expected_deliveries = link_registrations.len().saturating_mul(messages);
    let report = serde_json::json!({
        "suite": "sdkwork-im-game-data-channel-load",
        "capturedAt": "2027-01-02",
        "runtime": "sdkwork-im-data-transfer",
        "simulatedLinks": link_registrations.len(),
        "messages": messages,
        "mode": "broadcast",
        "deliveryTier": "realtime",
        "registerMs": register_elapsed.as_secs_f64() * 1000.0,
        "subscribeAllMs": subscribe_elapsed.as_secs_f64() * 1000.0,
        "publishWindowMs": publish_elapsed.as_secs_f64() * 1000.0,
        "p50PublishMs": percentile(&latencies_ns, 0.50),
        "p95PublishMs": percentile(&latencies_ns, 0.95),
        "p99PublishMs": percentile(&latencies_ns, 0.99),
        "maxPublishMs": percentile(&latencies_ns, 1.0),
        "deliveredLinksTotal": delivered_links_total,
        "expectedDeliveries": expected_deliveries,
        "stalledOrDropped": expected_deliveries.saturating_sub(delivered_links_total),
        "runtimeTotalDeliveries": stats.total_deliveries.to_string(),
        "runtimeTotalPublished": stats.total_messages_published.to_string(),
        "runtimeActiveLinks": stats.active_link_count.to_string(),
        "runtimePendingMessages": stats.pending_messages.to_string(),
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?
    );
    if delivered_links_total != expected_deliveries {
        return Err(format!(
            "fanout mismatch: delivered {delivered_links_total}, expected {expected_deliveries}"
        ));
    }
    // Keep receivers alive until the probe has finished collecting the report.
    drop(link_registrations);
    let _ = Duration::from_millis(1);
    Ok(())
}
