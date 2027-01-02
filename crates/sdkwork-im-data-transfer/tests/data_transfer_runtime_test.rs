use std::collections::BTreeMap;
use std::time::Duration;

use sdkwork_im_data_transfer::fragment::{DataFragment, FragmentReassembler};
use sdkwork_im_data_transfer::model::{
    CreateChannelRequest, DataCaller, DataChannelMode, DataDeliveryTier, DataMemberRole,
    DataTransportProtocol, PublishRequest, UpdateChannelRequest,
};
use sdkwork_im_data_transfer::wire::{
    CreateChannelHttpRequest, DataMessageView, DataPublishedPayload, CCP_DATA_PUBLISHED_SCHEMA,
};
use sdkwork_im_data_transfer::{DataTransferConfig, DataTransferError, DataTransferRuntime};

fn caller(id: &str) -> DataCaller {
    DataCaller::new("100001", "0", id, "user").with_device("dev_a")
}

fn caller_on(tenant: &str, org: &str, id: &str) -> DataCaller {
    DataCaller::new(tenant, org, id, "user")
}

fn test_config() -> DataTransferConfig {
    DataTransferConfig {
        publish_rate_per_second: 10_000.0,
        publish_burst: 20_000.0,
        ..DataTransferConfig::default()
    }
}

fn group_channel(runtime: &DataTransferRuntime, owner: &DataCaller) -> String {
    runtime
        .create_channel(
            owner,
            CreateChannelRequest {
                name: Some("match-room-1".into()),
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                ..CreateChannelRequest::default()
            },
        )
        .expect("group channel")
        .channel
        .channel_id
}

#[test]
fn direct_channel_is_created_once_and_scoped_to_both_members() {
    let runtime = DataTransferRuntime::new(test_config());
    let alice = caller("alice");
    let bob = caller("bob");
    let request = CreateChannelRequest {
        mode: DataChannelMode::Direct,
        direct_peer_principal_id: Some("bob".into()),
        delivery_class: Some(DataDeliveryTier::Realtime),
        ..CreateChannelRequest::default()
    };
    let first = runtime
        .create_channel(&alice, request.clone())
        .expect("first direct channel");
    assert!(first.created);
    let second = runtime
        .create_channel(&alice, request)
        .expect("idempotent direct channel");
    assert!(!second.created);
    assert_eq!(first.channel.channel_id, second.channel.channel_id);

    let members = runtime
        .list_members(&alice, first.channel.channel_id.as_str(), None, None)
        .expect("members");
    assert_eq!(members.items.len(), 2);
    assert!(!members.has_more);
    let bob_view = runtime
        .get_channel(&bob, first.channel.channel_id.as_str())
        .expect("peer can read direct channel");
    assert_eq!(bob_view.mode, DataChannelMode::Direct);

    let outsider = caller("mallory");
    let denied = runtime
        .get_channel(&outsider, first.channel.channel_id.as_str())
        .expect_err("outsider must not read direct channel");
    assert!(matches!(denied, DataTransferError::AccessDenied));

    let publish = runtime
        .publish(
            &bob,
            first.channel.channel_id.as_str(),
            PublishRequest {
                protocol: Some(DataTransportProtocol::Udp),
                payload: b"position".to_vec(),
                ..base_publish()
            },
        )
        .expect("peer publish");
    assert_eq!(publish.message.seq, 1);
    assert_eq!(publish.message.delivery_class, DataDeliveryTier::Realtime);
}

fn base_publish() -> PublishRequest {
    PublishRequest {
        client_message_id: None,
        delivery_class: None,
        protocol: None,
        priority: None,
        content_type: Some("application/octet-stream".into()),
        payload: Vec::new(),
        ttl_ms: None,
        exclude_device_id: None,
    }
}

#[test]
fn group_channel_publish_pull_ack_and_trim_flow() {
    let mut config = test_config();
    config.default_retained_messages_standard = 4;
    let runtime = DataTransferRuntime::new(config);
    let owner = caller("owner");
    let member = caller_on("100001", "0", "member");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("raid-group".into()),
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                max_retained_messages: Some(4),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    runtime
        .add_member(&owner, channel_id.as_str(), "member", "user", Some(DataMemberRole::Member))
        .expect("add member");

    for index in 0..6u8 {
        let payload = vec![index; 16];
        let outcome = runtime
            .publish(
                &member,
                channel_id.as_str(),
                PublishRequest {
                    client_message_id: Some(format!("client-{index}")),
                    protocol: Some(DataTransportProtocol::Tcp),
                    payload: payload.clone(),
                    ..base_publish()
                },
            )
            .expect("publish");
        assert_eq!(outcome.message.seq, u64::from(index) + 1);
        assert_eq!(outcome.message.payload, payload);
        assert!(!outcome.duplicate);
    }

    let pull = runtime
        .pull_messages(&owner, channel_id.as_str(), Some(0), Some(10))
        .expect("pull");
    assert_eq!(pull.items.len(), 4);
    assert_eq!(pull.items.first().map(|m| m.seq), Some(3));
    assert_eq!(pull.trimmed_through_seq, 2);
    assert!(!pull.has_more);

    let (acked, trimmed) = runtime.ack(&owner, channel_id.as_str(), 4).expect("ack");
    assert_eq!(acked, 4);
    assert_eq!(trimmed, 2);
    let after_ack = runtime
        .pull_messages(&owner, channel_id.as_str(), None, Some(10))
        .expect("pull default cursor");
    assert_eq!(after_ack.items.len(), 2);
    assert_eq!(after_ack.items[0].seq, 5);

    runtime
        .remove_member(&owner, channel_id.as_str(), "member")
        .expect("remove member");
    let denied = runtime
        .publish(
            &member,
            channel_id.as_str(),
            PublishRequest {
                payload: b"x".to_vec(),
                ..base_publish()
            },
        )
        .expect_err("removed member cannot publish");
    assert!(matches!(denied, DataTransferError::AccessDenied));
}

#[test]
fn broadcast_channel_fanout_reaches_subscribed_links_only() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller_on("100001", "0", "owner");
    let subscriber = caller_on("100001", "0", "subscriber");
    let outsider = caller_on("100001", "0", "outsider");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("arena-broadcast".into()),
                mode: DataChannelMode::Broadcast,
                delivery_class: Some(DataDeliveryTier::Realtime),
                ..CreateChannelRequest::default()
            },
        )
        .expect("broadcast channel")
        .channel
        .channel_id;

    runtime
        .add_member(
            &subscriber,
            channel_id.as_str(),
            "subscriber",
            "user",
            Some(DataMemberRole::Subscriber),
        )
        .expect("self join broadcast");

    let (subscriber_link, mut subscriber_rx) = runtime
        .register_link(&subscriber, "dev_sub")
        .expect("register subscriber link");
    let views = runtime
        .refresh_link_subscriptions(&subscriber_link, std::slice::from_ref(&channel_id))
        .expect("subscribe link");
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].latest_seq, 0);

    let (owner_link, mut owner_rx) = runtime
        .register_link(&owner, "dev_owner")
        .expect("register owner link");
    runtime
        .refresh_link_subscriptions(&owner_link, std::slice::from_ref(&channel_id))
        .expect("owner subscribe");
    let (outsider_link, mut outsider_rx) = runtime
        .register_link(&outsider, "dev_out")
        .expect("register outsider link");
    assert!(
        runtime
            .refresh_link_subscriptions(&outsider_link, std::slice::from_ref(&channel_id))
            .is_err()
    );

    let unauthorized = runtime
        .publish(
            &subscriber,
            channel_id.as_str(),
            PublishRequest {
                payload: b"spoof".to_vec(),
                ..base_publish()
            },
        )
        .expect_err("subscriber cannot publish broadcast");
    assert!(matches!(unauthorized, DataTransferError::AccessDenied));

    let outcome = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                payload: b"tick".to_vec(),
                ..base_publish()
            },
        )
        .expect("owner broadcast publish");
    assert_eq!(outcome.delivered_links, 2);
    let delivery = subscriber_rx
        .try_recv()
        .expect("subscriber receives broadcast");
    assert_eq!(delivery.message.payload, b"tick");
    assert_eq!(delivery.channel_mode, DataChannelMode::Broadcast);
    assert!(owner_rx.try_recv().is_ok());
    assert!(outsider_rx.try_recv().is_err());

    drop(subscriber_link);
    assert_eq!(runtime.stats().active_link_count, 2);
    drop(owner_link);
    assert_eq!(runtime.stats().active_link_count, 1);
    drop(outsider_link);
    assert_eq!(runtime.stats().active_link_count, 0);
}

#[test]
fn publish_is_idempotent_and_rate_limited() {
    let mut config = test_config();
    config.publish_rate_per_second = 2.0;
    config.publish_burst = 2.0;
    let runtime = DataTransferRuntime::new(config);
    let owner = caller("owner");
    let channel_id = group_channel(&runtime, &owner);

    let request = PublishRequest {
        client_message_id: Some("idem-1".into()),
        payload: b"payload".to_vec(),
        ..base_publish()
    };
    let first = runtime
        .publish(&owner, channel_id.as_str(), request.clone())
        .expect("first publish");
    let second = runtime
        .publish(&owner, channel_id.as_str(), request)
        .expect("duplicate publish");
    assert!(!first.duplicate);
    assert!(second.duplicate);
    assert_eq!(first.message.message_id, second.message.message_id);
    assert_eq!(runtime.stats().total_duplicates, 1);

    let third = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                client_message_id: Some("idem-2".into()),
                payload: b"payload-2".to_vec(),
                ..base_publish()
            },
        )
        .expect("second distinct publish");
    assert_eq!(third.message.seq, 2);
    let limited = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                client_message_id: Some("idem-3".into()),
                payload: b"payload-3".to_vec(),
                ..base_publish()
            },
        )
        .expect_err("third rapid publish exceeds burst");
    assert!(matches!(limited, DataTransferError::RateLimited { .. }));
    assert_eq!(runtime.stats().total_rate_limited, 1);
}

#[test]
fn payload_protocol_and_channel_policy_are_enforced() {
    let runtime = DataTransferRuntime::new(DataTransferConfig {
        max_payload_bytes_realtime: 8,
        ..test_config()
    });
    let owner = caller("owner");
    let channel = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Realtime),
                allowed_protocols: Some(vec![
                    DataTransportProtocol::Udp,
                    DataTransportProtocol::Tcp,
                ]),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel;
    let oversized = runtime
        .publish(
            &owner,
            channel.channel_id.as_str(),
            PublishRequest {
                payload: vec![1; 9],
                ..base_publish()
            },
        )
        .expect_err("oversized payload");
    assert!(matches!(oversized, DataTransferError::PayloadTooLarge { max: 8, .. }));

    let disallowed_protocol = runtime
        .publish(
            &owner,
            channel.channel_id.as_str(),
            PublishRequest {
                protocol: Some(DataTransportProtocol::WebSocket),
                payload: vec![1; 4],
                ..base_publish()
            },
        )
        .expect_err("disallowed protocol");
    assert!(matches!(
        disallowed_protocol,
        DataTransferError::InvalidRequest(_)
    ));

    let updated = runtime
        .update_channel(
            &owner,
            channel.channel_id.as_str(),
            UpdateChannelRequest {
                name: Some("renamed".into()),
                delivery_class: Some(DataDeliveryTier::Bulk),
                allowed_protocols: None,
                ttl_ms: Some(60_000),
                max_retained_messages: Some(16),
                metadata: Some(BTreeMap::from([(
                    "game".to_owned(),
                    "fps".to_owned(),
                )])),
            },
        )
        .expect("update channel");
    assert_eq!(updated.delivery_class, DataDeliveryTier::Bulk);
    assert_eq!(updated.name.as_deref(), Some("renamed"));
    assert_eq!(updated.metadata.get("game").map(String::as_str), Some("fps"));
}

#[test]
fn tenant_and_organization_isolation_hides_channels() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller_on("tenant-a", "0", "owner");
    let channel_id = runtime
        .create_channel(&owner, CreateChannelRequest::default())
        .expect("channel")
        .channel
        .channel_id;
    let other_tenant = caller_on("tenant-b", "0", "owner");
    let error = runtime
        .get_channel(&other_tenant, channel_id.as_str())
        .expect_err("cross tenant access");
    assert!(matches!(error, DataTransferError::ChannelNotFound));
    let other_org = caller_on("tenant-a", "org-2", "owner");
    let error = runtime
        .get_channel(&other_org, channel_id.as_str())
        .expect_err("cross organization access");
    assert!(matches!(error, DataTransferError::ChannelNotFound));
}

#[test]
fn list_channels_paginates_with_opaque_cursor() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    for index in 0..5 {
        runtime
            .create_channel(
                &owner,
                CreateChannelRequest {
                    name: Some(format!("channel-{index}")),
                    ..CreateChannelRequest::default()
                },
            )
            .expect("channel");
    }
    let first = runtime
        .list_channels(&owner, None, Some(2))
        .expect("first page");
    assert_eq!(first.items.len(), 2);
    assert!(first.has_more);
    let cursor = first.next_cursor.expect("cursor");
    let second = runtime
        .list_channels(&owner, Some(cursor.as_str()), Some(2))
        .expect("second page");
    assert_eq!(second.items.len(), 2);
    assert!(second.has_more);
    let third = runtime
        .list_channels(&owner, second.next_cursor.as_deref(), Some(2))
        .expect("third page");
    assert_eq!(third.items.len(), 1);
    assert!(!third.has_more);
    assert!(runtime.list_channels(&owner, Some("bad"), Some(2)).is_err());
}

#[test]
fn realtime_backpressure_drops_without_blocking_publish() {
    let mut config = test_config();
    config.link_queue_capacity = 16;
    config.default_retained_messages_realtime = 64;
    let runtime = DataTransferRuntime::new(config);
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Realtime),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    let member = caller_on("100001", "0", "member");
    runtime
        .add_member(&owner, channel_id.as_str(), "member", "user", None)
        .expect("add");
    let (link, mut link_rx) = runtime.register_link(&owner, "dev_a").expect("link");
    runtime
        .refresh_link_subscriptions(&link, std::slice::from_ref(&channel_id))
        .expect("subscribe");

    let mut dropped = 0usize;
    for index in 0..64 {
        let outcome = runtime
            .publish(
                &member,
                channel_id.as_str(),
                PublishRequest {
                    payload: vec![index as u8; 32],
                    ..base_publish()
                },
            )
            .expect("publish");
        dropped += outcome.dropped_links;
    }
    assert!(dropped > 0, "bounded link queue must drop realtime frames");
    assert!(runtime.stats().total_realtime_dropped > 0);
    assert!(link_rx.try_recv().is_ok());
}

#[test]
fn realtime_link_queue_drops_oldest_to_keep_fresh_frames() {
    let mut config = test_config();
    config.link_queue_capacity = 16;
    let runtime = DataTransferRuntime::new(config);
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Realtime),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    let (link, mut receiver) = runtime.register_link(&owner, "dev_a").expect("link");
    runtime
        .refresh_link_subscriptions(&link, std::slice::from_ref(&channel_id))
        .expect("subscribe");
    for index in 0..20u8 {
        runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    payload: vec![index; 8],
                    ..base_publish()
                },
            )
            .expect("publish");
    }
    let first = receiver.try_recv().expect("first retained frame");
    assert_eq!(first.message.seq, 5, "oldest four realtime frames must be evicted");
    let mut retained = vec![first.message.seq];
    while let Ok(delivery) = receiver.try_recv() {
        retained.push(delivery.message.seq);
    }
    assert_eq!(retained, (5..=20).collect::<Vec<_>>());
    assert_eq!(runtime.stats().total_realtime_dropped, 4);
}

#[test]
fn bulk_flood_does_not_starve_or_drop_realtime_frames() {
    let mut config = test_config();
    config.link_queue_capacity = 16;
    config.default_retained_messages_standard = 256;
    let runtime = DataTransferRuntime::new(config);
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                allowed_protocols: Some(vec![
                    DataTransportProtocol::Udp,
                    DataTransportProtocol::Tcp,
                ]),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    let (link, mut receiver) = runtime.register_link(&owner, "dev_a").expect("link");
    runtime
        .refresh_link_subscriptions(&link, std::slice::from_ref(&channel_id))
        .expect("subscribe");

    let mut bulk_dropped = 0usize;
    for index in 0..100u32 {
        let outcome = runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    delivery_class: Some(DataDeliveryTier::Bulk),
                    protocol: Some(DataTransportProtocol::Tcp),
                    client_message_id: Some(format!("bulk-{index}")),
                    payload: vec![1; 16],
                    ..base_publish()
                },
            )
            .expect("bulk publish");
        bulk_dropped += outcome.dropped_links;
    }
    assert!(bulk_dropped > 0, "bulk lane must shed overflow");
    let after_bulk = runtime.stats();
    assert_eq!(after_bulk.total_realtime_dropped, 0);
    assert!(after_bulk.total_backpressure_dropped > 0);

    for index in 0..8u8 {
        let outcome = runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    delivery_class: Some(DataDeliveryTier::Realtime),
                    protocol: Some(DataTransportProtocol::Udp),
                    client_message_id: Some(format!("rt-{index}")),
                    payload: vec![2; 16],
                    ..base_publish()
                },
            )
            .expect("realtime publish");
        assert_eq!(outcome.dropped_links, 0);
        assert_eq!(outcome.delivered_links, 1);
    }
    assert_eq!(runtime.stats().total_realtime_dropped, 0);
    for index in 0..8usize {
        let delivery = receiver.try_recv().expect("realtime prioritized");
        assert_eq!(delivery.message.delivery_class, DataDeliveryTier::Realtime);
        assert_eq!(delivery.message.client_message_id.as_deref(), Some(format!("rt-{index}").as_str()));
    }
    let mut remaining_bulk = 0usize;
    while let Ok(delivery) = receiver.try_recv() {
        assert_eq!(delivery.message.delivery_class, DataDeliveryTier::Bulk);
        remaining_bulk += 1;
    }
    assert!(remaining_bulk <= 8);
}

#[tokio::test]
async fn data_link_receiver_completes_async_recv_and_closes_after_drop() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Realtime),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    let (link, mut receiver) = runtime.register_link(&owner, "dev_async").expect("link");
    runtime
        .refresh_link_subscriptions(&link, std::slice::from_ref(&channel_id))
        .expect("subscribe");
    let runtime_for_publish = runtime.clone();
    let channel_for_publish = channel_id.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(10)).await;
        runtime_for_publish
            .publish(
                &owner,
                channel_for_publish.as_str(),
                PublishRequest {
                    payload: b"async-frame".to_vec(),
                    ..base_publish()
                },
            )
            .expect("publish");
    });
    let delivery = tokio::time::timeout(Duration::from_secs(2), receiver.recv())
        .await
        .expect("receiver timeout")
        .expect("delivery");
    assert_eq!(delivery.message.payload, b"async-frame");
    drop(link);
    assert!(receiver.try_recv().is_err());
    let closed = tokio::time::timeout(Duration::from_secs(1), receiver.recv())
        .await
        .expect("close timeout");
    assert!(closed.is_none());
}

#[test]
fn fragmentation_reassembles_out_of_order_and_rejects_corruption() {
    let payload: Vec<u8> = (0..5000u32).map(|value| (value % 251) as u8).collect();
    let fragments = sdkwork_im_data_transfer::fragment_payload("msg-1", &payload, 1024, 16)
        .expect("fragments");
    assert_eq!(fragments.len(), 5);
    let mut reassembler = FragmentReassembler::new(8, 2048, 64 * 1024, Duration::from_secs(30));
    let mut assembled = None;
    for fragment in fragments.iter().rev() {
        let outcome = reassembler
            .ingest(fragment.clone())
            .expect("ingest fragment");
        if outcome.is_some() {
            assembled = outcome;
        }
    }
    assert_eq!(assembled, Some(payload.clone()));
    assert_eq!(reassembler.pending_count(), 0);
    assert_eq!(reassembler.pending_bytes(), 0);

    let mut corrupted = fragments[0].clone();
    corrupted.payload[0] ^= 0xff;
    let mut single = FragmentReassembler::new(4, 1024, 4096, Duration::from_secs(30));
    let mut bad = corrupted;
    bad.fragment_count = 1;
    bad.fragment_index = 0;
    bad.total_bytes = bad.payload.len();
    let error = single.ingest(bad).expect_err("checksum mismatch");
    assert!(matches!(error, DataTransferError::FragmentError(_)));
}

#[test]
fn wire_views_serialize_int64_fields_as_decimal_strings() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = group_channel(&runtime, &owner);
    let outcome = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                payload: b"hello".to_vec(),
                ..base_publish()
            },
        )
        .expect("publish");
    let view = DataMessageView::from_message(&outcome.message);
    let json = serde_json::to_value(&view).expect("serialize view");
    assert_eq!(json["seq"], "1");
    assert!(json["createdAtMs"].is_string());
    assert_eq!(json["payloadBytes"], "5");
    let channel_view = sdkwork_im_data_transfer::wire::DataChannelView::from_channel(
        &runtime
            .get_channel(&owner, channel_id.as_str())
            .expect("channel view"),
    );
    let channel_json = serde_json::to_value(channel_view).expect("serialize channel");
    assert!(channel_json["maxPayloadBytes"].is_string());
    assert!(channel_json["ttlMs"].is_string());
    assert_eq!(view.payload_bytes().expect("decode"), b"hello");
    assert_eq!(view.payload_bytes().expect("decode").len(), 5);

    let published = DataPublishedPayload::new(&outcome.message, false, 1, 0);
    let published_json = serde_json::to_value(&published).expect("serialize published");
    assert_eq!(published_json["deliveredLinks"], "1");
    assert_eq!(published_json["droppedLinks"], "0");
    assert!(published_json.get("payloadOmitted").is_none());
    let compact = DataPublishedPayload::new_compact(&outcome.message, false, 1, 0);
    let compact_json = serde_json::to_value(&compact).expect("serialize compact published");
    assert_eq!(compact_json["payloadOmitted"], true);
    assert_eq!(compact_json["message"]["payload"], "");
    assert_eq!(compact_json["message"]["payloadBytes"], "5");
    assert_eq!(CCP_DATA_PUBLISHED_SCHEMA, "cc.data.published.v1");

    let fragment = sdkwork_im_data_transfer::wire::build_fragment_view(
        &outcome.message,
        DataChannelMode::Group,
        0,
        1,
        b"hello",
    );
    let fragment_json = serde_json::to_value(&fragment).expect("serialize fragment");
    assert_eq!(fragment_json["totalBytes"], "5");
    assert_eq!(fragment_json["seq"], "1");

    let error_payload = sdkwork_im_data_transfer::wire::DataErrorPayload::from_error(
        &DataTransferError::RateLimited {
            retry_after_ms: 50,
        },
    );
    let error_json = serde_json::to_value(&error_payload).expect("serialize error");
    assert_eq!(error_json["retryAfterMs"], "50");
}

#[test]
fn http_create_request_parses_camel_case_contract() {
    let request: CreateChannelHttpRequest = serde_json::from_value(serde_json::json!({
        "name": "lobby",
        "mode": "broadcast",
        "deliveryClass": "realtime",
        "allowedProtocols": ["udp", "tcp"],
        "ttlMs": "1500",
        "metadata": {"game": "fps"}
    }))
    .expect("parse request");
    let domain = request.into_domain().expect("convert request");
    assert_eq!(domain.mode, DataChannelMode::Broadcast);
    assert_eq!(domain.delivery_class, Some(DataDeliveryTier::Realtime));
    assert_eq!(domain.ttl_ms, Some(1500));
    let update: sdkwork_im_data_transfer::wire::UpdateChannelHttpRequest =
        serde_json::from_value(serde_json::json!({ "ttlMs": "4500" }))
            .expect("parse update request");
    assert_eq!(update.into_domain().expect("update domain").ttl_ms, Some(4500));
    assert_eq!(
        domain.allowed_protocols,
        Some(vec![DataTransportProtocol::Udp, DataTransportProtocol::Tcp])
    );
}

#[test]
fn ttl_expiry_skips_stale_messages_and_advances_pull_cursor() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                ttl_ms: Some(1),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    let outcome = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                ttl_ms: Some(1),
                payload: b"ephemeral".to_vec(),
                ..base_publish()
            },
        )
        .expect("publish");
    assert_eq!(outcome.message.seq, 1);
    std::thread::sleep(Duration::from_millis(10));
    let pull = runtime
        .pull_messages(&owner, channel_id.as_str(), Some(0), Some(10))
        .expect("pull");
    assert!(pull.items.is_empty());
    assert_eq!(pull.next_after_seq, 1);
    assert!(!pull.has_more);
}

#[test]
fn ack_cursor_is_monotonic_and_clamped_to_latest_sequence() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = group_channel(&runtime, &owner);
    for index in 0..3u8 {
        runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    payload: vec![index; 8],
                    ..base_publish()
                },
            )
            .expect("publish");
    }
    let (acked, _) = runtime.ack(&owner, channel_id.as_str(), 99).expect("ack");
    assert_eq!(acked, 3);
    let (acked, _) = runtime.ack(&owner, channel_id.as_str(), 2).expect("ack back");
    assert_eq!(acked, 3);
    let pull = runtime
        .pull_messages(&owner, channel_id.as_str(), None, Some(10))
        .expect("pull");
    assert_eq!(pull.acked_seq, 3);
    assert!(pull.items.is_empty());
}

#[test]
fn revoked_member_stops_receiving_realtime_fanout() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller_on("100001", "0", "owner");
    let member = caller_on("100001", "0", "member");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Realtime),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    runtime
        .add_member(&owner, channel_id.as_str(), "member", "user", None)
        .expect("add member");
    let (link, mut receiver) = runtime
        .register_link(&member, "dev_member")
        .expect("register link");
    runtime
        .refresh_link_subscriptions(&link, std::slice::from_ref(&channel_id))
        .expect("subscribe");
    runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                payload: b"before-revoke".to_vec(),
                ..base_publish()
            },
        )
        .expect("publish before revoke");
    assert_eq!(receiver.try_recv().expect("delivery").message.payload, b"before-revoke");

    runtime
        .remove_member(&owner, channel_id.as_str(), "member")
        .expect("remove member");
    runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                payload: b"after-revoke".to_vec(),
                ..base_publish()
            },
        )
        .expect("publish after revoke");
    assert!(receiver.try_recv().is_err());
}

#[test]
fn multi_channel_concurrent_fanout_regression() {
    let runtime = DataTransferRuntime::new(DataTransferConfig {
        publish_rate_per_second: 100_000.0,
        publish_burst: 100_000.0,
        link_queue_capacity: 2_048,
        default_retained_messages_realtime: 512,
        max_queued_messages_per_channel: 512,
        ..test_config()
    });
    let owner = caller("owner");
    let mut channels = Vec::new();
    for _ in 0..8u32 {
        let channel_id = runtime
            .create_channel(
                &owner,
                CreateChannelRequest {
                    mode: DataChannelMode::Group,
                    delivery_class: Some(DataDeliveryTier::Realtime),
                    max_retained_messages: Some(512),
                    ..CreateChannelRequest::default()
                },
            )
            .expect("channel")
            .channel
            .channel_id;
        channels.push(channel_id);
    }
    let mut links = Vec::new();
    for device_index in 0..4u32 {
        let (link, receiver) = runtime
            .register_link(&owner, &format!("dev_{device_index}"))
            .expect("register link");
        runtime
            .refresh_link_subscriptions(&link, channels.as_slice())
            .expect("subscribe all channels");
        links.push((link, receiver));
    }
    let started = std::time::Instant::now();
    let mut handles = Vec::new();
    for (worker, channel_id) in channels.iter().cloned().enumerate() {
        let runtime = runtime.clone();
        let owner = owner.clone();
        handles.push(std::thread::spawn(move || {
            for index in 0..200u32 {
                runtime
                    .publish(
                        &owner,
                        channel_id.as_str(),
                        PublishRequest {
                            client_message_id: Some(format!("{worker}-{index}")),
                            payload: vec![worker as u8; 64],
                            ..base_publish()
                        },
                    )
                    .expect("publish");
            }
        }));
    }
    for handle in handles {
        handle.join().expect("join");
    }
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(10),
        "concurrent multi-channel publish took {elapsed:?}"
    );
    let mut total_deliveries = 0usize;
    for (_, mut receiver) in links {
        while receiver.try_recv().is_ok() {
            total_deliveries += 1;
        }
    }
    assert_eq!(total_deliveries, 8 * 4 * 200);
    let stats = runtime.stats();
    assert_eq!(stats.total_messages_published, 1_600);
    assert_eq!(stats.total_deliveries, 6_400);
}

#[test]
fn concurrent_publishers_preserve_unique_monotonic_sequences() {
    let runtime = DataTransferRuntime::new(DataTransferConfig {
        publish_rate_per_second: 100_000.0,
        publish_burst: 100_000.0,
        default_retained_messages_standard: 4_000,
        max_queued_messages_per_channel: 4_000,
        ..test_config()
    });
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                max_retained_messages: Some(4_000),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    let mut handles = Vec::new();
    for worker in 0..8u32 {
        let runtime = runtime.clone();
        let owner = owner.clone();
        let channel_id = channel_id.clone();
        handles.push(std::thread::spawn(move || {
            let mut sequences = Vec::with_capacity(100);
            for index in 0..100u32 {
                let outcome = runtime
                    .publish(
                        &owner,
                        channel_id.as_str(),
                        PublishRequest {
                            client_message_id: Some(format!("{worker}-{index}")),
                            payload: vec![(worker % 251) as u8; 32],
                            ..base_publish()
                        },
                    )
                    .expect("concurrent publish");
                sequences.push(outcome.message.seq);
            }
            sequences
        }));
    }
    let mut all = Vec::new();
    for handle in handles {
        all.extend(handle.join().expect("join worker"));
    }
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 800);
    assert_eq!(all.first().copied(), Some(1));
    assert_eq!(all.last().copied(), Some(800));
    let stats = runtime.stats();
    assert_eq!(stats.total_messages_published, 800);
    assert_eq!(stats.channel_count, 1);
}

#[test]
fn role_management_prevents_privilege_escalation() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let publisher = caller("publisher");
    let peer_publisher = caller("peer_publisher");
    let channel_id = group_channel(&runtime, &owner);

    runtime
        .add_member(
            &owner,
            channel_id.as_str(),
            "publisher",
            "user",
            Some(DataMemberRole::Publisher),
        )
        .expect("owner grants publisher");
    runtime
        .add_member(&owner, channel_id.as_str(), "peer_publisher", "user", Some(DataMemberRole::Publisher))
        .expect("owner grants second publisher");
    runtime
        .add_member(&owner, channel_id.as_str(), "member", "user", Some(DataMemberRole::Member))
        .expect("owner adds member");

    // Publisher cannot mint another publisher.
    let denied = runtime
        .add_member(&publisher, channel_id.as_str(), "member_two", "user", Some(DataMemberRole::Publisher))
        .expect_err("publisher cannot grant publisher role");
    assert!(matches!(denied, DataTransferError::AccessDenied));

    // Publisher can add a regular member and manage its role.
    runtime
        .add_member(&publisher, channel_id.as_str(), "member_two", "user", Some(DataMemberRole::Member))
        .expect("publisher adds member");
    runtime
        .add_member(&publisher, channel_id.as_str(), "member_two", "user", Some(DataMemberRole::Subscriber))
        .expect("publisher adjusts regular member role");

    // Owner role is immutable even for owners acting through add_member.
    let err = runtime
        .add_member(&owner, channel_id.as_str(), "owner", "user", Some(DataMemberRole::Member))
        .expect_err("owner role cannot be demoted");
    assert!(matches!(err, DataTransferError::InvalidRequest(_)));
    runtime
        .remove_member(&owner, channel_id.as_str(), "publisher")
        .ok();
    runtime
        .add_member(
            &owner,
            channel_id.as_str(),
            "publisher",
            "user",
            Some(DataMemberRole::Publisher),
        )
        .expect("restore publisher");

    // Publisher cannot alter or remove owner or peer publishers.
    let err = runtime
        .add_member(&publisher, channel_id.as_str(), "owner", "user", Some(DataMemberRole::Subscriber))
        .expect_err("publisher cannot alter owner");
    assert!(matches!(err, DataTransferError::InvalidRequest(_)));
    let err = runtime
        .add_member(&publisher, channel_id.as_str(), "peer_publisher", "user", Some(DataMemberRole::Member))
        .expect_err("publisher cannot alter peer publisher");
    assert!(matches!(err, DataTransferError::AccessDenied));
    let err = runtime
        .remove_member(&publisher, channel_id.as_str(), "owner")
        .expect_err("publisher cannot remove owner");
    assert!(matches!(err, DataTransferError::InvalidRequest(_)));
    let err = runtime
        .remove_member(&publisher, channel_id.as_str(), "peer_publisher")
        .expect_err("publisher cannot remove peer publisher");
    assert!(matches!(err, DataTransferError::AccessDenied));

    // Owner retains authority over publisher promotion and removal.
    runtime
        .add_member(&owner, channel_id.as_str(), "member", "user", Some(DataMemberRole::Publisher))
        .expect("owner promotes member");
    runtime
        .add_member(&owner, channel_id.as_str(), "member", "user", Some(DataMemberRole::Member))
        .expect("owner demotes member");
    runtime
        .remove_member(&owner, channel_id.as_str(), "publisher")
        .expect("owner removes publisher");
    let members = runtime
        .list_members(&owner, channel_id.as_str(), None, None)
        .expect("members");
    let owner_view = members
        .items
        .iter()
        .find(|member| member.principal_id == "owner")
        .expect("owner present");
    assert_eq!(owner_view.role, DataMemberRole::Owner);
}

#[test]
fn stats_for_caller_scopes_metrics_and_resources() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller_on("tenant-a", "org-1", "owner");
    let peer = caller_on("tenant-a", "org-1", "peer");
    let other_tenant = caller_on("tenant-b", "org-1", "owner");
    let channel_id = group_channel(&runtime, &owner);
    runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                payload: b"telemetry".to_vec(),
                ..base_publish()
            },
        )
        .expect("publish");
    let (link, _receiver) = runtime.register_link(&owner, "dev_a").expect("link");

    let own_stats = runtime
        .stats_for_caller(&owner)
        .expect("owner stats");
    assert_eq!(own_stats.channel_count, 1);
    assert_eq!(own_stats.active_link_count, 1);
    assert_eq!(own_stats.total_channels_created, 1);
    assert_eq!(own_stats.total_messages_published, 1);
    assert_eq!(own_stats.total_message_bytes, "telemetry".len() as u64);
    assert_eq!(own_stats.pending_messages, 1);

    let peer_stats = runtime.stats_for_caller(&peer).expect("peer stats");
    assert_eq!(peer_stats.channel_count, 0);
    assert_eq!(peer_stats.active_link_count, 0);
    assert_eq!(peer_stats.total_messages_published, 0);

    let foreign_stats = runtime
        .stats_for_caller(&other_tenant)
        .expect("foreign tenant stats");
    assert_eq!(foreign_stats, Default::default());

    drop(link);
    assert_eq!(
        runtime
            .stats_for_caller(&owner)
            .expect("stats after link drop")
            .active_link_count,
        0
    );
    assert_eq!(runtime.stats().total_messages_published, 1);
}

#[test]
fn pull_page_size_defaults_and_bounds_are_contracted() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = group_channel(&runtime, &owner);
    for index in 0..25u8 {
        runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    client_message_id: Some(format!("page-{index}")),
                    payload: vec![index; 8],
                    ..base_publish()
                },
            )
            .expect("publish");
    }
    let default_page = runtime
        .pull_messages(&owner, channel_id.as_str(), None, None)
        .expect("default page");
    assert_eq!(default_page.items.len(), 20);
    assert!(default_page.has_more);
    let max_page = runtime
        .pull_messages(&owner, channel_id.as_str(), None, Some(200))
        .expect("max page");
    assert_eq!(max_page.items.len(), 25);
    assert!(!max_page.has_more);
    assert!(runtime
        .pull_messages(&owner, channel_id.as_str(), None, Some(201))
        .is_err());
    assert!(runtime
        .pull_messages(&owner, channel_id.as_str(), None, Some(0))
        .is_err());
}

#[test]
fn member_list_paginates_by_role_then_principal_with_opaque_cursor() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = group_channel(&runtime, &owner);
    runtime
        .add_member(&owner, channel_id.as_str(), "pub", "user", Some(DataMemberRole::Publisher))
        .expect("publisher");
    for principal in ["m_b", "m_a", "m_c", "sub"] {
        runtime
            .add_member(&owner, channel_id.as_str(), principal, "user", None)
            .expect("member");
    }
    runtime
        .add_member(&owner, channel_id.as_str(), "sub", "user", Some(DataMemberRole::Subscriber))
        .expect("subscriber");

    let first = runtime
        .list_members(&owner, channel_id.as_str(), None, Some(2))
        .expect("first page");
    assert_eq!(
        first
            .items
            .iter()
            .map(|member| member.principal_id.as_str())
            .collect::<Vec<_>>(),
        vec!["owner", "pub"]
    );
    assert!(first.has_more);
    let first_cursor = first.next_cursor.expect("cursor");
    let second = runtime
        .list_members(&owner, channel_id.as_str(), Some(&first_cursor), Some(2))
        .expect("second page");
    assert_eq!(
        second
            .items
            .iter()
            .map(|member| member.principal_id.as_str())
            .collect::<Vec<_>>(),
        vec!["m_a", "m_b"]
    );
    assert!(second.has_more);
    let third = runtime
        .list_members(
            &owner,
            channel_id.as_str(),
            second.next_cursor.as_deref(),
            Some(2),
        )
        .expect("third page");
    assert_eq!(
        third
            .items
            .iter()
            .map(|member| member.principal_id.as_str())
            .collect::<Vec<_>>(),
        vec!["m_c", "sub"]
    );
    assert!(!third.has_more);
    assert!(third.next_cursor.is_none());

    assert!(runtime
        .list_members(&owner, channel_id.as_str(), Some("bad"), Some(2))
        .is_err());
    assert!(runtime
        .list_members(&owner, channel_id.as_str(), None, Some(0))
        .is_err());
    assert!(runtime
        .list_members(&owner, channel_id.as_str(), None, Some(201))
        .is_err());
}

#[test]
fn concurrent_direct_channel_creation_is_idempotent() {
    let runtime = DataTransferRuntime::new(test_config());
    let mut handles = Vec::new();
    for worker in 0..16u32 {
        let runtime = runtime.clone();
        handles.push(std::thread::spawn(move || {
            let (caller_id, peer_id) = if worker % 2 == 0 {
                ("alice", "bob")
            } else {
                ("bob", "alice")
            };
            let caller = caller(caller_id);
            let outcome = runtime
                .create_channel(
                    &caller,
                    CreateChannelRequest {
                        mode: DataChannelMode::Direct,
                        direct_peer_principal_id: Some(peer_id.into()),
                        delivery_class: Some(DataDeliveryTier::Realtime),
                        ..CreateChannelRequest::default()
                    },
                )
                .expect("concurrent direct create");
            (outcome.channel.channel_id, outcome.created)
        }));
    }
    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.join().expect("join direct creator"));
    }
    let channel_id = results[0].0.clone();
    assert!(results.iter().all(|(id, _)| id == &channel_id));
    assert_eq!(results.iter().filter(|(_, created)| *created).count(), 1);
    let stats = runtime.stats();
    assert_eq!(stats.channel_count, 1);
    assert_eq!(stats.total_channels_created, 1);
}

#[test]
fn node_channel_capacity_reservation_is_atomic_under_concurrency() {
    let runtime = DataTransferRuntime::new(DataTransferConfig {
        max_total_channels: 5,
        publish_rate_per_second: 10_000.0,
        publish_burst: 20_000.0,
        ..DataTransferConfig::default()
    });
    let mut handles = Vec::new();
    for index in 0..20u32 {
        let runtime = runtime.clone();
        handles.push(std::thread::spawn(move || {
            let caller = caller_on(&format!("tenant-{index}"), "0", "owner");
            runtime.create_channel(&caller, CreateChannelRequest::default())
        }));
    }
    let mut created = 0usize;
    let mut capacity_errors = 0usize;
    for handle in handles {
        match handle.join().expect("join creator") {
            Ok(_) => created += 1,
            Err(DataTransferError::CapacityExceeded(_)) => capacity_errors += 1,
            Err(other) => panic!("unexpected create error: {other}"),
        }
    }
    assert_eq!(created, 5);
    assert_eq!(capacity_errors, 15);
    let stats = runtime.stats();
    assert_eq!(stats.channel_count, 5);
    assert_eq!(stats.total_channels_created, 5);
}

#[test]
fn identifiers_and_subscription_fanout_are_bounded() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = group_channel(&runtime, &owner);

    let long_kind = "k".repeat(65);
    let error = runtime
        .add_member(&owner, channel_id.as_str(), "member", long_kind.as_str(), None)
        .expect_err("overlong principal kind must be rejected");
    assert!(matches!(error, DataTransferError::InvalidRequest(_)));

    let error = runtime
        .add_member(&owner, channel_id.as_str(), "member", "us\ner", None)
        .expect_err("control characters in principal kind must be rejected");
    assert!(matches!(error, DataTransferError::InvalidRequest(_)));

    let error = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Direct,
                direct_peer_principal_id: Some("peer".into()),
                direct_peer_principal_kind: Some(long_kind.clone()),
                ..CreateChannelRequest::default()
            },
        )
        .expect_err("overlong direct peer kind must be rejected");
    assert!(matches!(error, DataTransferError::InvalidRequest(_)));

    let error = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                exclude_device_id: Some("d".repeat(129)),
                payload: b"x".to_vec(),
                ..base_publish()
            },
        )
        .expect_err("overlong excludeDeviceId must be rejected");
    assert!(matches!(error, DataTransferError::InvalidRequest(_)));

    let error = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                exclude_device_id: Some("dev\n1".into()),
                payload: b"x".to_vec(),
                ..base_publish()
            },
        )
        .expect_err("control characters in excludeDeviceId must be rejected");
    assert!(matches!(error, DataTransferError::InvalidRequest(_)));

    let mut bad_caller = caller("owner");
    bad_caller.principal_kind = long_kind;
    let error = runtime
        .create_channel(&bad_caller, CreateChannelRequest::default())
        .expect_err("overlong caller principal kind must be rejected");
    assert!(matches!(error, DataTransferError::InvalidRequest(_)));

    let (link, _receiver) = runtime.register_link(&owner, "dev_bounds").expect("link");
    let too_many_channels: Vec<String> = (0..1_025)
        .map(|index| format!("dch_{index:04}"))
        .collect();
    let error = runtime
        .refresh_link_subscriptions(&link, too_many_channels.as_slice())
        .expect_err("subscription fanout must be bounded");
    assert!(matches!(error, DataTransferError::InvalidRequest(_)));
}

#[test]
fn runtime_rate_buckets_and_metric_scopes_are_bounded() {
    let runtime = DataTransferRuntime::new(DataTransferConfig {
        max_rate_limit_buckets: 3,
        max_metric_scopes: 2,
        publish_rate_per_second: 10_000.0,
        publish_burst: 20_000.0,
        ..DataTransferConfig::default()
    });
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;
    let members = ["m1", "m2", "m3"];
    for principal in members {
        runtime
            .add_member(&owner, channel_id.as_str(), principal, "user", None)
            .expect("add member");
    }
    runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                payload: b"owner".to_vec(),
                ..base_publish()
            },
        )
        .expect("owner publish");
    for (index, principal) in members.iter().enumerate() {
        let member = caller(principal);
        runtime
            .publish(
                &member,
                channel_id.as_str(),
                PublishRequest {
                    client_message_id: Some(format!("bounded-{index}")),
                    payload: vec![index as u8; 8],
                    ..base_publish()
                },
            )
            .expect("member publish");
        assert!(runtime.rate_limit_bucket_count() <= 3);
        assert!(runtime.metric_scope_count() <= 2);
    }
    // The evicted owner scope must still be usable after budget pressure.
    runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                payload: b"owner-again".to_vec(),
                ..base_publish()
            },
        )
        .expect("owner publish after eviction");
    assert!(runtime.rate_limit_bucket_count() <= 3);
    assert!(runtime.metric_scope_count() <= 2);
}

#[test]
fn link_publish_chunk_assembly_enforces_checksum_and_metadata() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let (link, _receiver) = runtime.register_link(&owner, "dev_upload").expect("link");
    let payload = (0..70 * 1024)
        .map(|index| (index % 251) as u8)
        .collect::<Vec<u8>>();
    let checksum = sdkwork_im_data_transfer::fragment::payload_checksum(payload.as_slice());
    let chunks: Vec<&[u8]> = payload.chunks(32 * 1024).collect();
    for (index, chunk) in chunks.iter().enumerate() {
        let fragment = DataFragment {
            message_id: "upl-1".into(),
            fragment_index: index as u32,
            fragment_count: chunks.len() as u32,
            total_bytes: payload.len(),
            checksum,
            payload: chunk.to_vec(),
        };
        let outcome = link
            .ingest_publish_chunk("upl-1", "meta-a", fragment)
            .expect("chunk ingest");
        if index + 1 == chunks.len() {
            assert_eq!(outcome.expect("assembled payload"), payload);
        } else {
            assert!(outcome.is_none());
        }
    }

    let first = DataFragment {
        message_id: "upl-2".into(),
        fragment_index: 0,
        fragment_count: 2,
        total_bytes: 6,
        checksum: sdkwork_im_data_transfer::fragment::payload_checksum(b"abcdef"),
        payload: b"abc".to_vec(),
    };
    assert!(link
        .ingest_publish_chunk("upl-2", "meta-a", first)
        .expect("first chunk")
        .is_none());
    let mismatch = DataFragment {
        message_id: "upl-2".into(),
        fragment_index: 1,
        fragment_count: 2,
        total_bytes: 6,
        checksum: sdkwork_im_data_transfer::fragment::payload_checksum(b"abcdef"),
        payload: b"def".to_vec(),
    };
    let error = link
        .ingest_publish_chunk("upl-2", "meta-b", mismatch)
        .expect_err("metadata mismatch must be rejected");
    assert!(matches!(error, DataTransferError::FragmentError(_)));

    let bad_checksum = DataFragment {
        message_id: "upl-3".into(),
        fragment_index: 0,
        fragment_count: 1,
        total_bytes: 3,
        checksum: 12_345,
        payload: b"abc".to_vec(),
    };
    let error = link
        .ingest_publish_chunk("upl-3", "meta-a", bad_checksum)
        .expect_err("checksum mismatch must be rejected");
    assert!(matches!(error, DataTransferError::FragmentError(_)));

    let retry = DataFragment {
        message_id: "upl-4".into(),
        fragment_index: 0,
        fragment_count: 1,
        total_bytes: 3,
        checksum: sdkwork_im_data_transfer::fragment::payload_checksum(b"xyz"),
        payload: b"xyz".to_vec(),
    };
    assert_eq!(
        link.ingest_publish_chunk("upl-4", "meta-a", retry)
            .expect("retry upload"),
        Some(b"xyz".to_vec())
    );
}

#[test]
fn pull_window_budget_truncates_and_rejects_oversized_single_message() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = group_channel(&runtime, &owner);
    for index in 0..4u8 {
        runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    client_message_id: Some(format!("budget-{index}")),
                    payload: vec![index; 40],
                    ..base_publish()
                },
            )
            .expect("publish");
    }
    let first = runtime
        .pull_messages_with_budget(&owner, channel_id.as_str(), Some(0), Some(10), Some(2_500))
        .expect("budgeted first page");
    assert_eq!(first.items.len(), 2);
    assert_eq!(first.next_after_seq, 2);
    assert!(first.has_more);
    let second = runtime
        .pull_messages_with_budget(
            &owner,
            channel_id.as_str(),
            Some(first.next_after_seq),
            Some(10),
            Some(2_500),
        )
        .expect("budgeted second page");
    assert_eq!(second.items.len(), 2);
    assert_eq!(second.next_after_seq, 4);
    assert!(!second.has_more);

    let error = runtime
        .pull_messages_with_budget(&owner, channel_id.as_str(), Some(0), Some(10), Some(500))
        .expect_err("single message above budget must fail");
    assert!(matches!(error, DataTransferError::PayloadTooLarge { .. }));
    assert!(runtime
        .pull_messages_with_budget(&owner, channel_id.as_str(), Some(0), Some(10), Some(0))
        .is_err());
}

#[test]
fn subscriber_index_fans_out_only_to_channel_subscribers_and_cleans_up_closed_links() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner");
    let channel_id = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("world-chat".into()),
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                ..CreateChannelRequest::default()
            },
        )
        .expect("channel")
        .channel
        .channel_id;

    // Register many unrelated links that are never subscribed to the channel.
    // They must not be scanned or receive any frame when the channel publishes.
    let mut unrelated = Vec::new();
    for index in 0..256u32 {
        unrelated.push(
            runtime
                .register_link(&owner, &format!("idle-{index}"))
                .expect("unrelated link"),
        );
    }

    // Two active subscribers: one primary device and one secondary device.
    let (primary_link, mut primary_receiver) = runtime
        .register_link(&owner, "dev-primary")
        .expect("primary link");
    let (secondary_link, mut secondary_receiver) = runtime
        .register_link(&owner, "dev-secondary")
        .expect("secondary link");
    runtime
        .refresh_link_subscriptions(&primary_link, std::slice::from_ref(&channel_id))
        .expect("primary subscribe");
    runtime
        .refresh_link_subscriptions(&secondary_link, std::slice::from_ref(&channel_id))
        .expect("secondary subscribe");

    for index in 0..10u8 {
        let outcome = runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    client_message_id: Some(format!("world-{index}")),
                    payload: vec![index],
                    ..base_publish()
                },
            )
            .expect("publish");
        assert_eq!(outcome.delivered_links, 2);
        assert_eq!(outcome.dropped_links, 0);
    }
    for index in 0..10u8 {
        assert_eq!(
            primary_receiver.try_recv().expect("primary delivery").message.payload,
            vec![index]
        );
        assert_eq!(
            secondary_receiver.try_recv().expect("secondary delivery").message.payload,
            vec![index]
        );
    }

    // Unsubscribing a link removes it from the channel index without impacting
    // the other subscriber.
    let empty: Vec<String> = Vec::new();
    runtime
        .refresh_link_subscriptions(&secondary_link, empty.as_slice())
        .expect("secondary unsubscribe");
    let outcome = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                client_message_id: Some("world-after-unsubscribe".into()),
                payload: vec![99],
                ..base_publish()
            },
        )
        .expect("publish after unsubscribe");
    assert_eq!(outcome.delivered_links, 1);
    assert!(secondary_receiver.try_recv().is_err());
    assert_eq!(
        primary_receiver.try_recv().expect("primary remains").message.payload,
        vec![99]
    );

    // Dropping every surviving registration removes dead weak subscribers on
    // the next publish and delivers nothing.
    drop(primary_link);
    drop(secondary_link);
    drop(unrelated);
    let outcome = runtime
        .publish(
            &owner,
            channel_id.as_str(),
            PublishRequest {
                client_message_id: Some("world-after-close".into()),
                payload: vec![100],
                ..base_publish()
            },
        )
        .expect("publish after close");
    assert_eq!(outcome.delivered_links, 0);
    assert_eq!(runtime.stats().total_messages_published, 12);
}
fn game_profile_metadata(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn game_custom_transfer_profiles_are_validated_and_preserved() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner-profile");

    let reliable = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("chess-match".into()),
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Standard),
                allowed_protocols: Some(vec![
                    DataTransportProtocol::Tcp,
                    DataTransportProtocol::WebSocket,
                ]),
                max_members: Some(8),
                max_payload_bytes: Some(64 * 1024),
                max_retained_messages: Some(512),
                metadata: game_profile_metadata(&[
                    ("sdkwork.game.key", "chess"),
                    ("sdkwork.data.scenario", "reliable-event"),
                    ("sdkwork.data.schema", "game.chess.move.v1"),
                    ("sdkwork.data.schemaVersion", "1"),
                    ("chess.variant", "standard"),
                ]),
                ..CreateChannelRequest::default()
            },
        )
        .expect("reliable game profile");
    assert_eq!(
        reliable.channel.metadata.get("sdkwork.game.key").map(String::as_str),
        Some("chess")
    );
    assert_eq!(
        reliable.channel.metadata.get("chess.variant").map(String::as_str),
        Some("standard")
    );
    assert_eq!(reliable.channel.max_members, 8);
    assert_eq!(reliable.channel.max_retained_messages, 512);

    let realtime = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("arena-state".into()),
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Realtime),
                allowed_protocols: Some(vec![
                    DataTransportProtocol::Udp,
                    DataTransportProtocol::WebSocket,
                ]),
                metadata: game_profile_metadata(&[
                    ("sdkwork.game.key", "moba-arena"),
                    ("sdkwork.data.scenario", "realtime-state"),
                    ("sdkwork.data.schema", "game.moba.position.v1"),
                    ("sdkwork.data.schemaVersion", "2"),
                ]),
                ..CreateChannelRequest::default()
            },
        )
        .expect("realtime game profile");
    assert_eq!(realtime.channel.delivery_class, DataDeliveryTier::Realtime);

    let snapshot = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("replay-snapshot".into()),
                mode: DataChannelMode::Group,
                delivery_class: Some(DataDeliveryTier::Bulk),
                metadata: game_profile_metadata(&[
                    ("sdkwork.game.key", "replay"),
                    ("sdkwork.data.scenario", "bulk-snapshot"),
                    ("sdkwork.data.schema", "game.replay.snapshot.v1"),
                    ("sdkwork.data.schemaVersion", "1"),
                ]),
                ..CreateChannelRequest::default()
            },
        )
        .expect("bulk game profile");
    assert_eq!(snapshot.channel.delivery_class, DataDeliveryTier::Bulk);

    let announcement = runtime
        .create_channel(
            &owner,
            CreateChannelRequest {
                name: Some("world-announcements".into()),
                mode: DataChannelMode::Broadcast,
                delivery_class: Some(DataDeliveryTier::Standard),
                metadata: game_profile_metadata(&[
                    ("sdkwork.game.key", "world"),
                    ("sdkwork.data.scenario", "broadcast-announcement"),
                    ("sdkwork.data.schema", "game.world.notice.v1"),
                    ("sdkwork.data.schemaVersion", "1"),
                ]),
                ..CreateChannelRequest::default()
            },
        )
        .expect("broadcast announcement profile");
    assert_eq!(announcement.channel.mode, DataChannelMode::Broadcast);
}

#[test]
fn invalid_game_transfer_profiles_are_rejected() {
    let runtime = DataTransferRuntime::new(test_config());
    let owner = caller("owner-invalid-profile");

    let invalid_scenario = runtime.create_channel(
        &owner,
        CreateChannelRequest {
            mode: DataChannelMode::Group,
            delivery_class: Some(DataDeliveryTier::Standard),
            metadata: game_profile_metadata(&[
                ("sdkwork.game.key", "chess"),
                ("sdkwork.data.scenario", "matchmaking"),
            ]),
            ..CreateChannelRequest::default()
        },
    );
    assert!(matches!(invalid_scenario, Err(DataTransferError::InvalidRequest(_))));

    let mismatched_tier = runtime.create_channel(
        &owner,
        CreateChannelRequest {
            mode: DataChannelMode::Group,
            delivery_class: Some(DataDeliveryTier::Realtime),
            metadata: game_profile_metadata(&[
                ("sdkwork.game.key", "chess"),
                ("sdkwork.data.scenario", "reliable-event"),
            ]),
            ..CreateChannelRequest::default()
        },
    );
    assert!(matches!(mismatched_tier, Err(DataTransferError::InvalidRequest(_))));

    let broadcast_on_group = runtime.create_channel(
        &owner,
        CreateChannelRequest {
            mode: DataChannelMode::Group,
            delivery_class: Some(DataDeliveryTier::Standard),
            metadata: game_profile_metadata(&[
                ("sdkwork.game.key", "world"),
                ("sdkwork.data.scenario", "broadcast-announcement"),
            ]),
            ..CreateChannelRequest::default()
        },
    );
    assert!(matches!(broadcast_on_group, Err(DataTransferError::InvalidRequest(_))));

    let invalid_schema = runtime.create_channel(
        &owner,
        CreateChannelRequest {
            mode: DataChannelMode::Group,
            delivery_class: Some(DataDeliveryTier::Standard),
            metadata: game_profile_metadata(&[
                ("sdkwork.game.key", "chess"),
                ("sdkwork.data.scenario", "reliable-event"),
                ("sdkwork.data.schema", "Game.Chess.Move"),
            ]),
            ..CreateChannelRequest::default()
        },
    );
    assert!(matches!(invalid_schema, Err(DataTransferError::InvalidRequest(_))));

    let invalid_version = runtime.create_channel(
        &owner,
        CreateChannelRequest {
            mode: DataChannelMode::Group,
            delivery_class: Some(DataDeliveryTier::Standard),
            metadata: game_profile_metadata(&[
                ("sdkwork.game.key", "chess"),
                ("sdkwork.data.scenario", "reliable-event"),
                ("sdkwork.data.schema", "game.chess.move.v1"),
                ("sdkwork.data.schemaVersion", "0"),
            ]),
            ..CreateChannelRequest::default()
        },
    );
    assert!(matches!(invalid_version, Err(DataTransferError::InvalidRequest(_))));

    let channel_id = group_channel(&runtime, &owner);
    let invalid_update = runtime.update_channel(
        &owner,
        channel_id.as_str(),
        UpdateChannelRequest {
            name: None,
            delivery_class: None,
            allowed_protocols: None,
            ttl_ms: None,
            max_retained_messages: None,
            metadata: Some(game_profile_metadata(&[
                ("sdkwork.game.key", "chess"),
                ("sdkwork.data.scenario", "bulk-snapshot"),
            ])),
        },
    );
    assert!(matches!(invalid_update, Err(DataTransferError::InvalidRequest(_))));

    let updated = runtime
        .update_channel(
            &owner,
            channel_id.as_str(),
            UpdateChannelRequest {
                name: None,
                delivery_class: None,
                allowed_protocols: None,
                ttl_ms: None,
                max_retained_messages: None,
                metadata: Some(game_profile_metadata(&[
                    ("sdkwork.game.key", "chess"),
                    ("sdkwork.data.scenario", "reliable-event"),
                    ("sdkwork.data.schema", "game.chess.event.v2"),
                    ("sdkwork.data.schemaVersion", "2"),
                ])),
            },
        )
        .expect("valid metadata update");
    assert_eq!(
        updated.metadata.get("sdkwork.data.schema").map(String::as_str),
        Some("game.chess.event.v2")
    );
}

#[test]
fn snapshot_store_restores_channels_messages_and_cursors_after_restart() {
    let path = std::env::temp_dir().join(format!(
        "sdkwork-im-data-transfer-snapshot-{}-{}.json",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let store = std::sync::Arc::new(
        sdkwork_im_data_transfer::JsonFileSnapshotStore::new(path.clone()),
    );
    let owner = caller("alice");
    let channel_id;
    let published_seq;
    {
        let runtime = DataTransferRuntime::new(test_config())
            .with_node_id("node-a")
            .with_snapshot_store(store.clone());
        channel_id = group_channel(&runtime, &owner);
        runtime
            .add_member(&owner, channel_id.as_str(), "bob", "user", Some(DataMemberRole::Member))
            .expect("add member");
        let outcome = runtime
            .publish(
                &owner,
                channel_id.as_str(),
                PublishRequest {
                    client_message_id: Some("persist-1".into()),
                    delivery_class: Some(DataDeliveryTier::Standard),
                    protocol: Some(DataTransportProtocol::Tcp),
                    priority: None,
                    content_type: Some("application/json".into()),
                    payload: b"{\"move\":1}".to_vec(),
                    ttl_ms: None,
                    exclude_device_id: None,
                },
            )
            .expect("publish");
        published_seq = outcome.message.seq;
        runtime
            .ack(&owner, channel_id.as_str(), published_seq)
            .expect("ack");
    }

    let restored = DataTransferRuntime::new(test_config())
        .with_node_id("node-a")
        .with_snapshot_store(store.clone());
    restored.load_snapshot().expect("load snapshot");
    let fetched = restored
        .get_channel(&owner, channel_id.as_str())
        .expect("restored channel");
    assert_eq!(fetched.channel_id, channel_id);
    assert_eq!(restored.channel_latest_seq(&owner, channel_id.as_str()).expect("seq"), published_seq);
    let pulled = restored
        .pull_messages(&owner, channel_id.as_str(), Some(0), Some(10))
        .expect("pull restored");
    assert_eq!(pulled.items.len(), 1);
    assert_eq!(pulled.items[0].payload, b"{\"move\":1}");
    assert_eq!(pulled.acked_seq, published_seq);
    let members = restored
        .list_members(&owner, channel_id.as_str(), None, Some(10))
        .expect("list restored members");
    assert!(members.items.iter().any(|member| member.principal_id == "bob"));
    let _ = std::fs::remove_file(path);
}

#[derive(Default)]
struct RecordingClusterTransport {
    events: std::sync::Mutex<Vec<sdkwork_im_data_transfer::DataTransferClusterEvent>>,
}

impl sdkwork_im_data_transfer::DataTransferClusterTransport for RecordingClusterTransport {
    fn publish_event(
        &self,
        event: sdkwork_im_data_transfer::DataTransferClusterEvent,
    ) -> Result<(), String> {
        self.events.lock().expect("events lock").push(event);
        Ok(())
    }
}

impl RecordingClusterTransport {
    fn drain(&self) -> Vec<sdkwork_im_data_transfer::DataTransferClusterEvent> {
        let mut guard = self.events.lock().expect("events lock");
        std::mem::take(&mut *guard)
    }
}

#[test]
fn cluster_events_replicate_channel_members_messages_and_cursors_between_nodes() {
    let hub = std::sync::Arc::new(RecordingClusterTransport::default());
    let node_a = DataTransferRuntime::new(test_config())
        .with_node_id("node-a")
        .with_cluster_transport(hub.clone());
    let node_b = DataTransferRuntime::new(test_config())
        .with_node_id("node-b")
        .with_cluster_transport(hub.clone());
    let alice = caller_on("100001", "0", "alice").with_device("dev_a");
    let bob = caller_on("100001", "0", "bob").with_device("dev_b");

    let channel = node_a
        .create_channel(
            &alice,
            CreateChannelRequest {
                name: Some("cross-node-world".into()),
                mode: DataChannelMode::Broadcast,
                delivery_class: Some(DataDeliveryTier::Realtime),
                allowed_protocols: Some(vec![DataTransportProtocol::WebSocket]),
                ..CreateChannelRequest::default()
            },
        )
        .expect("create channel")
        .channel;
    for event in hub.drain() {
        node_b.apply_cluster_event(event).expect("apply create event");
    }
    let bob_member = node_a
        .add_member(
            &alice,
            channel.channel_id.as_str(),
            "bob",
            "user",
            Some(DataMemberRole::Subscriber),
        )
        .expect("add subscriber");
    assert_eq!(bob_member.principal_id, "bob");
    for event in hub.drain() {
        node_b.apply_cluster_event(event).expect("apply member event");
    }

    let (registration, mut receiver) = node_b
        .register_link(&bob, "dev_b")
        .expect("register bob link");
    node_b
        .refresh_link_subscriptions(&registration, std::slice::from_ref(&channel.channel_id))
        .expect("subscribe bob link on node b");

    let published = node_a
        .publish(
            &alice,
            channel.channel_id.as_str(),
            PublishRequest {
                client_message_id: Some("cross-node-1".into()),
                delivery_class: Some(DataDeliveryTier::Realtime),
                protocol: Some(DataTransportProtocol::WebSocket),
                priority: None,
                content_type: Some("application/json".into()),
                payload: b"{\"emote\":\"gg\"}".to_vec(),
                ttl_ms: None,
                exclude_device_id: None,
            },
        )
        .expect("publish on node a");
    for event in hub.drain() {
        node_b.apply_cluster_event(event).expect("apply message event");
    }
    let delivery = receiver
        .try_recv()
        .expect("remote node delivers replicated frame locally");
    assert_eq!(delivery.message.message_id, published.message.message_id);
    assert_eq!(delivery.message.payload, b"{\"emote\":\"gg\"}");

    let pulled = node_b
        .pull_messages(&bob, channel.channel_id.as_str(), Some(0), Some(10))
        .expect("pull on node b");
    assert_eq!(pulled.items.len(), 1);
    assert_eq!(pulled.items[0].seq, 1);

    let acked = node_b
        .ack(&bob, channel.channel_id.as_str(), 1)
        .expect("ack on node b");
    assert_eq!(acked.0, 1);
    for event in hub.drain() {
        node_a.apply_cluster_event(event).expect("apply ack event");
    }
    let pulled_after_ack = node_a
        .pull_messages(&bob, channel.channel_id.as_str(), None, Some(10))
        .expect("pull on node a uses replicated ack cursor");
    assert_eq!(pulled_after_ack.acked_seq, 1);
    assert!(pulled_after_ack.items.is_empty());
}
