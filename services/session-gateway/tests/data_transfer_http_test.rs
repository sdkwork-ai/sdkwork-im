use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use im_app_context::DualTokenRequestBuilderExt;
use serde_json::{Value, json};
use tower::ServiceExt;

mod test_env;

fn request(
    method: &str,
    uri: &str,
    user: &str,
    device: &str,
    body: Option<Value>,
) -> Request<Body> {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .with_dual_token_tenant("100001")
        .with_dual_token_user(user)
        .with_dual_token_actor_kind("user")
        .with_dual_token_session(format!("s_{device}"))
        .with_dual_token_device(device);
    match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request body"),
        None => builder.body(Body::empty()).expect("request"),
    }
}

async fn send(app: &axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body collect")
        .to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            json!({ "raw": String::from_utf8_lossy(&bytes).to_string() })
        })
    };
    (status, value)
}

fn base64_payload(value: &str) -> String {
    sdkwork_utils_rust::base64_encode(value.as_bytes())
}

#[tokio::test]
async fn data_channel_http_direct_group_and_broadcast_lifecycle() {
    let _env = test_env::dev_test_environment();
    let app = session_gateway::build_app();

    // Direct channel: owner creates, peer joins implicitly, peer publishes and pulls.
    let (status, created) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "mode": "direct",
                "directPeerPrincipalId": "2",
                "deliveryClass": "realtime",
                "allowedProtocols": ["udp", "tcp"],
                "ttlMs": "30000"
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create direct: {created}");
    assert_eq!(created["code"], 0);
    let direct_id = created["data"]["item"]["channelId"]
        .as_str()
        .expect("direct channel id")
        .to_owned();
    assert_eq!(created["data"]["item"]["mode"], "direct");
    assert_eq!(created["data"]["item"]["ttlMs"], "30000");
    assert!(created["data"]["item"]["maxPayloadBytes"].is_string());

    let (status, retrieved) = send(
        &app,
        request(
            "GET",
            &format!("/im/v3/api/data/channels/{direct_id}"),
            "2",
            "d_two",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "peer retrieve: {retrieved}");
    assert_eq!(retrieved["data"]["item"]["channelId"], direct_id);

    let (status, published) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{direct_id}/messages"),
            "1",
            "d_one",
            Some(json!({
                "clientMessageId": "move-1",
                "protocol": "udp",
                "payload": base64_payload("player-position")
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "publish: {published}");
    assert_eq!(published["data"]["item"]["message"]["seq"], "1");
    assert_eq!(published["data"]["item"]["duplicate"], false);

    // Duplicate client message id is idempotent.
    let (status, duplicate) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{direct_id}/messages"),
            "1",
            "d_one",
            Some(json!({
                "clientMessageId": "move-1",
                "protocol": "udp",
                "payload": base64_payload("player-position")
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(duplicate["data"]["item"]["duplicate"], true);
    assert_eq!(duplicate["data"]["item"]["message"]["seq"], "1");

    let (status, pulled) = send(
        &app,
        request(
            "GET",
            &format!("/im/v3/api/data/channels/{direct_id}/messages?page_size=10"),
            "2",
            "d_two",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "pull: {pulled}");
    assert_eq!(pulled["data"]["items"].as_array().expect("items").len(), 1);
    assert_eq!(
        pulled["data"]["items"][0]["payload"],
        base64_payload("player-position")
    );
    assert_eq!(pulled["data"]["pageInfo"]["mode"], "cursor");

    let (status, acked) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{direct_id}/ack"),
            "2",
            "d_two",
            Some(json!({ "ackedSeq": "1" })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "ack: {acked}");
    assert_eq!(acked["data"]["item"]["ackedSeq"], "1");

    // Group channel: owner adds member, member publishes, outsider denied.
    let (status, group) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "name": "raid",
                "mode": "group",
                "deliveryClass": "standard",
                "maxRetainedMessages": 50
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "group create: {group}");
    let group_id = group["data"]["item"]["channelId"]
        .as_str()
        .expect("group channel id")
        .to_owned();

    let (status, member) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{group_id}/members"),
            "1",
            "d_one",
            Some(json!({ "principalId": "2", "role": "member" })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "add member: {member}");
    assert_eq!(member["data"]["item"]["principalId"], "2");

    let (status, member_publish) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{group_id}/messages"),
            "2",
            "d_two",
            Some(json!({
                "protocol": "tcp",
                "deliveryClass": "standard",
                "payload": base64_payload("raid-state")
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "member publish: {member_publish}");

    let (status, outsider_publish) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{group_id}/messages"),
            "3",
            "d_three",
            Some(json!({ "payload": base64_payload("intrusion") })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "outsider denied: {outsider_publish}");

    let (status, members) = send(
        &app,
        request(
            "GET",
            &format!("/im/v3/api/data/channels/{group_id}/members"),
            "2",
            "d_two",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(members["data"]["items"].as_array().expect("members").len(), 2);

    let (status, first_members_page) = send(
        &app,
        request(
            "GET",
            &format!("/im/v3/api/data/channels/{group_id}/members?page_size=1"),
            "2",
            "d_two",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "member page 1: {first_members_page}");
    assert_eq!(first_members_page["data"]["items"][0]["principalId"], "1");
    assert_eq!(first_members_page["data"]["pageInfo"]["hasMore"], true);
    let member_cursor = first_members_page["data"]["pageInfo"]["nextCursor"]
        .as_str()
        .expect("member cursor")
        .to_owned();
    let (status, second_members_page) = send(
        &app,
        request(
            "GET",
            &format!(
                "/im/v3/api/data/channels/{group_id}/members?page_size=1&cursor={member_cursor}"
            ),
            "2",
            "d_two",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "member page 2: {second_members_page}");
    assert_eq!(second_members_page["data"]["items"][0]["principalId"], "2");
    assert_eq!(second_members_page["data"]["pageInfo"]["hasMore"], false);

    // Broadcast channel: subscriber self-joins, cannot publish, owner publishes.
    let (status, broadcast) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "name": "arena",
                "mode": "broadcast",
                "deliveryClass": "realtime"
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "broadcast create: {broadcast}");
    let broadcast_id = broadcast["data"]["item"]["channelId"]
        .as_str()
        .expect("broadcast channel id")
        .to_owned();

    let (status, joined) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{broadcast_id}/members"),
            "2",
            "d_two",
            Some(json!({ "principalId": "2", "role": "subscriber" })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "self join: {joined}");
    assert_eq!(joined["data"]["item"]["role"], "subscriber");

    let (status, subscriber_publish) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{broadcast_id}/messages"),
            "2",
            "d_two",
            Some(json!({ "payload": base64_payload("spoof") })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "subscriber publish denied: {subscriber_publish}");

    let (status, owner_publish) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{broadcast_id}/messages"),
            "1",
            "d_one",
            Some(json!({ "payload": base64_payload("tick") })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "owner publish: {owner_publish}");

    // Paginated channel list and stats.
    let (status, listed) = send(
        &app,
        request(
            "GET",
            "/im/v3/api/data/channels?page_size=2",
            "1",
            "d_one",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "list channels: {listed}");
    assert_eq!(listed["data"]["items"].as_array().expect("channels").len(), 2);
    assert_eq!(listed["data"]["pageInfo"]["hasMore"], true);
    let cursor = listed["data"]["pageInfo"]["nextCursor"]
        .as_str()
        .expect("next cursor")
        .to_owned();
    let (status, listed_next) = send(
        &app,
        request(
            "GET",
            &format!("/im/v3/api/data/channels?page_size=2&cursor={cursor}"),
            "1",
            "d_one",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "list next: {listed_next}");
    assert_eq!(listed_next["data"]["items"].as_array().expect("next").len(), 1);

    let (status, stats) = send(
        &app,
        request("GET", "/im/v3/api/data/stats", "1", "d_one", None),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "stats: {stats}");
    assert_eq!(stats["data"]["item"]["channelCount"], "3");

    // Delete direct channel returns 204 with no body.
    let (status, body) = send(
        &app,
        request(
            "DELETE",
            &format!("/im/v3/api/data/channels/{direct_id}"),
            "1",
            "d_one",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_null());
}

#[tokio::test]
async fn data_channel_publish_rate_limit_returns_retry_after_header() {
    let _env = test_env::dev_test_environment();
    let previous_rate = std::env::var("SDKWORK_IM_DATA_PUBLISH_RATE_PER_SECOND").ok();
    let previous_burst = std::env::var("SDKWORK_IM_DATA_PUBLISH_BURST").ok();
    // SAFETY: this test holds the process-wide dev test environment lock and
    // restores the variables immediately after building the app.
    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("SDKWORK_IM_DATA_PUBLISH_RATE_PER_SECOND", "0.001");
        std::env::set_var("SDKWORK_IM_DATA_PUBLISH_BURST", "1");
    }
    let app = session_gateway::build_app();
    #[allow(unsafe_code)]
    unsafe {
        match previous_rate {
            Some(value) => std::env::set_var("SDKWORK_IM_DATA_PUBLISH_RATE_PER_SECOND", value),
            None => std::env::remove_var("SDKWORK_IM_DATA_PUBLISH_RATE_PER_SECOND"),
        }
        match previous_burst {
            Some(value) => std::env::set_var("SDKWORK_IM_DATA_PUBLISH_BURST", value),
            None => std::env::remove_var("SDKWORK_IM_DATA_PUBLISH_BURST"),
        }
    }
    let (status, created) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "mode": "group",
                "deliveryClass": "realtime",
                "maxPayloadBytes": "128"
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create channel: {created}");
    let channel_id = created["data"]["item"]["channelId"]
        .as_str()
        .expect("channel id")
        .to_owned();

    let mut limited = None;
    for index in 0..8u32 {
        let request = request(
            "POST",
            &format!("/im/v3/api/data/channels/{channel_id}/messages"),
            "1",
            "d_one",
            Some(json!({
                "clientMessageId": format!("rate-{index}"),
                "protocol": "udp",
                "payload": base64_payload("r")
            })),
        );
        let response = app.clone().oneshot(request).await.expect("publish response");
        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get("retry-after")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            limited = Some(retry_after);
            break;
        }
        assert_eq!(response.status(), StatusCode::CREATED);
    }
    let retry_after = limited.expect("burst must eventually hit rate limit");
    assert!(
        retry_after
            .as_deref()
            .is_some_and(|value| value.parse::<u64>().is_ok_and(|seconds| seconds >= 1)),
        "rate limit response must expose Retry-After seconds, got: {retry_after:?}"
    );
}

#[tokio::test]
async fn data_channel_http_rejects_invalid_requests_and_unauthorized_access() {
    let _env = test_env::dev_test_environment();
    let app = session_gateway::build_app();

    let (status, _) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "mode": "direct",
                "directPeerPrincipalId": "1"
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, created) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "mode": "group",
                "deliveryClass": "realtime",
                "maxPayloadBytes": "16"
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create bounded: {created}");
    let channel_id = created["data"]["item"]["channelId"]
        .as_str()
        .expect("channel id")
        .to_owned();

    let (status, too_large) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{channel_id}/messages"),
            "1",
            "d_one",
            Some(json!({ "payload": base64_payload("this payload is definitely too large") })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "too large: {too_large}");

    let (status, invalid_base64) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{channel_id}/messages"),
            "1",
            "d_one",
            Some(json!({ "payload": "not!base64" })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "invalid base64: {invalid_base64}");

    let (status, _) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{channel_id}/messages"),
            "2",
            "d_two",
            Some(json!({ "payload": base64_payload("nope") })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn data_channel_http_publish_accepts_bulk_payload_above_default_body_limit() {
    let _env = test_env::dev_test_environment();
    let app = session_gateway::build_app();
    let (status, created) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "name": "bulk-transfer",
                "mode": "group",
                "deliveryClass": "bulk",
                "protocol": "tcp"
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create bulk channel: {created}");
    let channel_id = created["data"]["item"]["channelId"]
        .as_str()
        .expect("channel id")
        .to_owned();

    let payload = vec![0x5au8; 4 * 1024 * 1024];
    let (status, published) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{channel_id}/messages"),
            "1",
            "d_one",
            Some(json!({
                "clientMessageId": "bulk-4mib",
                "deliveryClass": "bulk",
                "protocol": "tcp",
                "payload": sdkwork_utils_rust::base64_encode(payload.as_slice())
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "bulk publish: {published}");
    assert_eq!(published["data"]["item"]["message"]["payloadBytes"], "4194304");
    assert_eq!(
        published["data"]["item"]["message"]["payload"],
        sdkwork_utils_rust::base64_encode(payload.as_slice())
    );
}

#[tokio::test]
async fn data_channel_http_supports_game_defined_transfer_profiles() {
    let _env = test_env::dev_test_environment();
    let app = session_gateway::build_app();

    let (status, created) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "name": "chess-match",
                "mode": "group",
                "deliveryClass": "standard",
                "allowedProtocols": ["tcp", "websocket"],
                "maxMembers": 8,
                "maxPayloadBytes": "65536",
                "ttlMs": "60000",
                "maxRetainedMessages": 128,
                "metadata": {
                    "sdkwork.game.key": "chess",
                    "sdkwork.data.scenario": "reliable-event",
                    "sdkwork.data.schema": "game.chess.move.v1",
                    "sdkwork.data.schemaVersion": "1",
                    "chess.variant": "standard"
                }
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create game profile: {created}");
    let item = &created["data"]["item"];
    let channel_id = item["channelId"].as_str().expect("game channel id").to_owned();
    assert_eq!(item["metadata"]["sdkwork.game.key"], "chess");
    assert_eq!(item["metadata"]["sdkwork.data.scenario"], "reliable-event");
    assert_eq!(item["metadata"]["sdkwork.data.schema"], "game.chess.move.v1");
    assert_eq!(item["metadata"]["sdkwork.data.schemaVersion"], "1");
    assert_eq!(item["metadata"]["chess.variant"], "standard");
    assert_eq!(item["maxMembers"], 8);
    assert_eq!(item["maxPayloadBytes"], "65536");
    assert_eq!(item["maxRetainedMessages"], 128);
    assert_eq!(item["ttlMs"], "60000");

    let (status, member) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{channel_id}/members"),
            "1",
            "d_one",
            Some(json!({ "principalId": "2", "role": "member" })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "add game member: {member}");

    let envelope = serde_json::to_string(&json!({
        "schema": "game.chess.move.v1",
        "schemaVersion": 1,
        "gameKey": "chess",
        "sentAtMs": "42",
        "payload": { "from": "e2", "to": "e4" }
    }))
    .expect("game envelope");
    let (status, published) = send(
        &app,
        request(
            "POST",
            &format!("/im/v3/api/data/channels/{channel_id}/messages"),
            "2",
            "d_two",
            Some(json!({
                "clientMessageId": "move-1",
                "protocol": "websocket",
                "deliveryClass": "standard",
                "contentType": "application/json",
                "payload": base64_payload(&envelope)
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "game publish: {published}");
    assert_eq!(published["data"]["item"]["message"]["contentType"], "application/json");

    let (status, pulled) = send(
        &app,
        request(
            "GET",
            &format!("/im/v3/api/data/channels/{channel_id}/messages?page_size=10"),
            "1",
            "d_one",
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "game pull: {pulled}");
    assert_eq!(
        pulled["data"]["items"][0]["payload"],
        base64_payload(&envelope)
    );

    let (status, invalid_update) = send(
        &app,
        request(
            "PATCH",
            &format!("/im/v3/api/data/channels/{channel_id}"),
            "1",
            "d_one",
            Some(json!({
                "metadata": {
                    "sdkwork.game.key": "chess",
                    "sdkwork.data.scenario": "bulk-snapshot"
                }
            })),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "scenario/tier mismatch must reject: {invalid_update}"
    );

    let (status, updated) = send(
        &app,
        request(
            "PATCH",
            &format!("/im/v3/api/data/channels/{channel_id}"),
            "1",
            "d_one",
            Some(json!({
                "metadata": {
                    "sdkwork.game.key": "chess",
                    "sdkwork.data.scenario": "reliable-event",
                    "sdkwork.data.schema": "game.chess.event.v2",
                    "sdkwork.data.schemaVersion": "2",
                    "chess.variant": "blitz"
                }
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "valid profile update: {updated}");
    assert_eq!(
        updated["data"]["item"]["metadata"]["sdkwork.data.schema"],
        "game.chess.event.v2"
    );
    assert_eq!(updated["data"]["item"]["metadata"]["chess.variant"], "blitz");

    let (status, invalid_create) = send(
        &app,
        request(
            "POST",
            "/im/v3/api/data/channels",
            "1",
            "d_one",
            Some(json!({
                "name": "invalid-game-profile",
                "mode": "group",
                "deliveryClass": "standard",
                "metadata": {
                    "sdkwork.game.key": "Chess",
                    "sdkwork.data.scenario": "reliable-event"
                }
            })),
        ),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "invalid profile token must reject: {invalid_create}"
    );
}
