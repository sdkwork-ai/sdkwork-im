//! HTTP-level tests for the IM Cloud Open API: real framework pipeline,
//! application server key resolver, user-token resolver, and envelope shapes.

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::Router;
use http_body_util::BodyExt;
use im_cloud_service::{
    AdminScope, AppScope, CloudService, CreateApplicationRequest, CreateCredentialRequest,
    CreateUserRequest, IssueTokenRequest,
};
use serde_json::{Value, json};
use tower::ServiceExt;

fn database_url() -> String {
    if let Ok(url) = std::env::var("SDKWORK_DATABASE_URL")
        && !url.trim().is_empty()
    {
        return url;
    }
    let host = std::env::var("SDKWORK_DATABASE_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port = std::env::var("SDKWORK_DATABASE_PORT").unwrap_or_else(|_| "5432".to_owned());
    let name = std::env::var("SDKWORK_DATABASE_NAME").expect("database name");
    let user = std::env::var("SDKWORK_DATABASE_USERNAME").expect("database user");
    let password = std::env::var("SDKWORK_DATABASE_PASSWORD").unwrap_or_default();
    format!("postgres://{user}:{password}@{host}:{port}/{name}?sslmode=disable")
}

fn service() -> CloudService {
    use std::sync::Once;
    let service = CloudService::from_database_url(&database_url()).expect("pool");
    static SCHEMA: Once = Once::new();
    SCHEMA.call_once(|| {
        service.ensure_cloud_schema().expect("cloud schema");
    });
    service
}

fn unique_tenant() -> String {
    format!(
        "imcloudhttp{}",
        sdkwork_utils_rust::random_string(16).to_ascii_lowercase()
    )
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(request)
        .await
        .expect("request must not fail at the transport layer");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body must collect")
        .to_bytes();
    if bytes.is_empty() {
        (status, Value::Null)
    } else {
        let value = serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()));
        (status, value)
    }
}

fn json_request(method: &str, uri: &str, api_key: &str, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-api-key", api_key)
        .header("x-sdkwork-request-id", "cloud-http-test");
    let body = match body {
        Some(value) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    builder.body(body).expect("request")
}

fn bearer_request(method: &str, uri: &str, token: &str, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header("access-token", token)
        .header("x-sdkwork-request-id", "cloud-http-test");
    let body = match body {
        Some(value) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    builder.body(body).expect("request")
}

#[tokio::test]
async fn cloud_open_api_round_trip_with_server_key_and_user_token() {
    // The blocking PostgreSQL client owns its own runtime and must be driven
    // from a blocking thread, exactly as the route handlers do through
    // `spawn_cloud`.
    let (service, credential, app_scope, alice_token) =
        tokio::task::spawn_blocking(|| {
            let service = service();
            let tenant = unique_tenant();
            let admin = AdminScope::new(&tenant, "0");
            let app = service
                .create_application_sync(
                    &admin,
                    &CreateApplicationRequest {
                        app_key: "httpapp".to_owned(),
                        name: "HTTP App".to_owned(),
                        ..Default::default()
                    },
                    "tester",
                )
                .expect("application");
            let credential = service
                .create_credential_sync(
                    &admin,
                    &app.application_id,
                    "development",
                    &CreateCredentialRequest {
                        kind: "server".to_owned(),
                        ..Default::default()
                    },
                    "tester",
                )
                .expect("server credential");
            let app_scope =
                AppScope::new(&tenant, "0", &app.application_id, "development");
            for user in ["alice", "bob"] {
                service
                    .create_user_sync(
                        &app_scope,
                        &CreateUserRequest {
                            user_id: user.to_owned(),
                            ..Default::default()
                        },
                    )
                    .expect("user");
            }
            let alice_token = service
                .issue_user_token_sync(
                    &app_scope,
                    "alice",
                    &IssueTokenRequest {
                        device_name: Some("http test".to_owned()),
                        ..Default::default()
                    },
                )
                .expect("alice token");
            (service, credential, app_scope, alice_token)
        })
        .await
        .expect("setup task");

    let router = sdkwork_routes_im_cloud_open_api::build_public_app(service.clone());

    // A server key creates an application user (201 + data.item).
    let (status, body) = send(
        &router,
        json_request(
            "POST",
            "/im/v3/api/cloud/users",
            &credential.secret,
            Some(json!({"userId": "charlie", "nickname": "Charlie"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    assert_eq!(body["data"]["item"]["userId"], json!("charlie"));
    assert_eq!(body["code"], json!(0));

    // Lists use data.items + data.pageInfo.
    let (status, body) = send(
        &router,
        json_request("GET", "/im/v3/api/cloud/users?page_size=2", &credential.secret, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(body["data"]["pageInfo"]["mode"], json!("cursor"));
    assert!(body["data"].get("pageInfo").is_some());

    // Retry/retrieve shape.
    let (status, body) = send(
        &router,
        json_request("GET", "/im/v3/api/cloud/users/alice", &credential.secret, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["item"]["userId"], json!("alice"));

    // The server issues a user token (201 + data.item.token).
    let (status, body) = send(
        &router,
        json_request(
            "POST",
            "/im/v3/api/cloud/users/alice/tokens",
            &credential.secret,
            Some(json!({"deviceName": "HTTP device"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let token = body["data"]["item"]["token"]
        .as_str()
        .expect("token")
        .to_owned();
    let http_device_id = body["data"]["item"]["deviceId"]
        .as_str()
        .expect("device id")
        .to_owned();
    assert!(token.starts_with("imut."));

    // Client surface resolves the user token.
    let (status, body) = send(
        &router,
        bearer_request("GET", "/im/v3/api/cloud/client/me", &token, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["item"]["userId"], json!("alice"));

    // Direct conversation (201 + data.item).
    let (status, body) = send(
        &router,
        bearer_request(
            "POST",
            "/im/v3/api/cloud/client/conversations/direct",
            &token,
            Some(json!({"peerUserId": "bob"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let conversation_id = body["data"]["item"]["conversationId"]
        .as_str()
        .expect("conversation id")
        .to_owned();

    // Sending a message is a create (201 + data.item).
    let (status, body) = send(
        &router,
        bearer_request(
            "POST",
            &format!("/im/v3/api/cloud/client/conversations/{conversation_id}/messages"),
            &token,
            Some(json!({
                "messageType": "text",
                "payload": {"text": "hello via http"},
                "clientMsgId": "http-1"
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    assert_eq!(body["data"]["item"]["messageSeq"], json!("1"));
    let message_id = body["data"]["item"]["messageId"]
        .as_str()
        .expect("message id")
        .to_owned();

    // Editing a message is an update (200 + data.item).
    let (status, body) = send(
        &router,
        bearer_request(
            "PATCH",
            &format!(
                "/im/v3/api/cloud/client/conversations/{conversation_id}/messages/{message_id}"
            ),
            &token,
            Some(json!({"payload": {"text": "hello via http (edited)"}})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["item"]["status"], json!("edited"));
    assert_eq!(
        body["data"]["item"]["payload"]["text"],
        json!("hello via http (edited)")
    );

    // Client history uses items + pageInfo.
    let (status, body) = send(
        &router,
        bearer_request(
            "GET",
            &format!("/im/v3/api/cloud/client/conversations/{conversation_id}/messages"),
            &token,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(body["data"]["pageInfo"]["mode"], json!("cursor"));

    // Inbox list.
    let (status, body) = send(
        &router,
        bearer_request(
            "GET",
            "/im/v3/api/cloud/client/conversations",
            &token,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["items"][0]["conversationId"], json!(conversation_id));

    // Read and recall are commands (200 + data.accepted).
    let (status, body) = send(
        &router,
        bearer_request(
            "POST",
            &format!("/im/v3/api/cloud/client/conversations/{conversation_id}/read"),
            &token,
            Some(json!({"readSeq": "1"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["accepted"], json!(true));

    let (status, body) = send(
        &router,
        bearer_request(
            "POST",
            &format!(
                "/im/v3/api/cloud/client/conversations/{conversation_id}/messages/{message_id}/recall"
            ),
            &token,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["accepted"], json!(true));
    assert_eq!(body["data"]["status"], json!("recalled"));

    // A server key must not call client endpoints.
    let (status, _) = send(
        &router,
        json_request(
            "GET",
            "/im/v3/api/cloud/client/me",
            &credential.secret,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // A user token must not call server endpoints.
    let (status, _) = send(
        &router,
        bearer_request("GET", "/im/v3/api/cloud/users", &token, None),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Missing or unknown server keys fail closed.
    let (status, body) = send(
        &router,
        json_request("GET", "/im/v3/api/cloud/users", "imsk_wrong.secret", None),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_ne!(body["code"], json!(0), "error body must carry a numeric code: {body}");

    // Deleting a device is 204 with no body and revokes its sessions.
    let (status, body) = send(
        &router,
        bearer_request(
            "DELETE",
            &format!("/im/v3/api/cloud/client/me/devices/{http_device_id}"),
            &token,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(body.is_null());
    let (status, _) = send(
        &router,
        bearer_request("GET", "/im/v3/api/cloud/client/me", &token, None),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Server usage is a retrieve (200 + data.item).
    let (status, body) = send(
        &router,
        json_request(
            "GET",
            "/im/v3/api/cloud/usage",
            &credential.secret,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert!(body["data"]["item"]["metrics"].is_array());

    // A second device session remains valid after the first device is revoked,
    // and it can read the conversation membership.
    let (status, body) = send(
        &router,
        bearer_request(
            "GET",
            &format!("/im/v3/api/cloud/client/conversations/{conversation_id}/members"),
            &alice_token.token,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["items"].as_array().map(Vec::len), Some(2));
    let _ = (&app_scope, &alice_token.device_id);
}

#[tokio::test]
async fn cloud_game_room_http_round_trip() {
    let (service, credential, late_token) = tokio::task::spawn_blocking(|| {
        let service = service();
        let tenant = unique_tenant();
        let admin = AdminScope::new(&tenant, "0");
        let app = service
            .create_application_sync(
                &admin,
                &CreateApplicationRequest {
                    app_key: "gamehttp".to_owned(),
                    name: "Game HTTP App".to_owned(),
                    ..Default::default()
                },
                "tester",
            )
            .expect("application");
        let credential = service
            .create_credential_sync(
                &admin,
                &app.application_id,
                "development",
                &CreateCredentialRequest {
                    kind: "server".to_owned(),
                    ..Default::default()
                },
                "tester",
            )
            .expect("server credential");
        let app_scope = AppScope::new(&tenant, "0", &app.application_id, "development");
        for user in ["owner", "player", "late"] {
            service
                .create_user_sync(
                    &app_scope,
                    &CreateUserRequest {
                        user_id: user.to_owned(),
                        ..Default::default()
                    },
                )
                .expect("user");
        }
        let late_token = service
            .issue_user_token_sync(
                &app_scope,
                "late",
                &IssueTokenRequest {
                    device_name: Some("late device".to_owned()),
                    ..Default::default()
                },
            )
            .expect("late token")
            .token;
        (service, credential, late_token)
    })
    .await
    .expect("setup task");

    let router = sdkwork_routes_im_cloud_open_api::build_public_app(service.clone());
    let (status, body) = send(
        &router,
        json_request(
            "POST",
            "/im/v3/api/cloud/game_rooms",
            &credential.secret,
            Some(json!({
                "gameId": "chess",
                "name": "HTTP Room",
                "ownerUserId": "owner",
                "memberUserIds": ["player"],
                "maxMembers": "2",
                "metadata": {"tier": "gold"}
            })),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body: {body}");
    let room_id = body["data"]["item"]["roomId"].as_str().expect("room id").to_owned();
    assert_eq!(body["data"]["item"]["memberCount"], json!("2"));

    let (status, body) = send(
        &router,
        json_request(
            "GET",
            "/im/v3/api/cloud/game_rooms?page_size=10&status=active",
            &credential.secret,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert!(
        body["data"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|item| item["roomId"] == json!(room_id))
    );

    let (status, body) = send(
        &router,
        json_request(
            "PATCH",
            &format!("/im/v3/api/cloud/game_rooms/{room_id}"),
            &credential.secret,
            Some(json!({"name": "HTTP Room 2", "maxMembers": "3"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["item"]["name"], json!("HTTP Room 2"));
    assert_eq!(body["data"]["item"]["maxMembers"], json!("3"));

    let (status, body) = send(
        &router,
        bearer_request("GET", "/im/v3/api/cloud/client/game_rooms", &late_token, None),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert!(body["data"]["items"].is_array());

    let (status, body) = send(
        &router,
        bearer_request(
            "POST",
            &format!("/im/v3/api/cloud/client/game_rooms/{room_id}/join"),
            &late_token,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["item"]["memberCount"], json!("3"));

    let (status, body) = send(
        &router,
        bearer_request(
            "POST",
            &format!("/im/v3/api/cloud/client/game_rooms/{room_id}/leave"),
            &late_token,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["item"]["memberCount"], json!("2"));

    let (status, body) = send(
        &router,
        json_request(
            "DELETE",
            &format!("/im/v3/api/cloud/game_rooms/{room_id}"),
            &credential.secret,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "body: {body}");

    let (status, body) = send(
        &router,
        json_request(
            "GET",
            &format!("/im/v3/api/cloud/game_rooms/{room_id}"),
            &credential.secret,
            None,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body: {body}");
    assert_eq!(body["data"]["item"]["status"], json!("dissolved"));
}
