mod common;

use std::sync::Arc;

use axum::body::Body;
use axum::http::StatusCode;
use http_body_util::BodyExt;
use session_gateway::{
    RealtimeClusterBridge, RealtimeDeliveryRuntime, RealtimeSubscriptionItemInput,
};
use tower::ServiceExt;

use common::{control_plane_json_body, control_plane_write_request};

fn scoped_control_app_with_cluster(
    realtime_cluster: Arc<session_gateway::RealtimeClusterBridge>,
) -> axum::Router {
    // The framework layer resolves its security policy from the process
    // environment, so the test environment must be pinned before the layer is
    // built; sibling tests in this binary run concurrently.
    ensure_test_environment();
    sdkwork_web_axum::with_web_request_context(
        governance_service::build_domain_app_with_cluster(realtime_cluster),
        sdkwork_im_web_bootstrap::test_support::im_service_test_framework_layer(
            &["tenant"],
            &["control.read", "control.write"],
            governance_service::route_manifest::backend_route_manifest(),
        ),
    )
}

fn scoped_control_app(
    realtime_cluster: Arc<session_gateway::RealtimeClusterBridge>,
    ops_runtime: Arc<ops_service::OpsRuntime>,
    audit_runtime: Arc<audit_service::AuditRuntime>,
) -> axum::Router {
    // See `scoped_control_app_with_cluster`: the security policy is resolved
    // from the process environment when the layer is built.
    ensure_test_environment();
    sdkwork_web_axum::with_web_request_context(
        sdkwork_routes_im_governance_backend_api::build_domain_router_with_governance_sinks(
            automation_service::default_automation_runtime(),
            realtime_cluster,
            ops_runtime,
            audit_runtime,
        ),
        sdkwork_im_web_bootstrap::test_support::im_service_test_framework_layer(
            &["tenant"],
            &["control.read", "control.write"],
            sdkwork_routes_im_governance_backend_api::route_manifest(),
        ),
    )
}

fn ensure_test_environment() {
    static TEST_ENVIRONMENT: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    TEST_ENVIRONMENT.get_or_init(|| {
        // Safety: one-time bootstrap under OnceLock; process env write is
        // single-threaded here. `AuditRuntime::from_env` (pulled in by the
        // composed gateway router) fail-closes in production without
        // `SDKWORK_DATABASE_URL`; these tests run on the in-memory ledger.
        // The workspace lints deny `unsafe_code`; this reviewed process-identity
        // env-bootstrap site opts back in locally (deny is allow-overrideable).
        #[allow(unsafe_code)]
        unsafe {
            std::env::set_var("SDKWORK_IM_ENVIRONMENT", "test");
        }
    });
}

#[tokio::test]
async fn test_control_plane_can_drain_and_migrate_routes() {
    ensure_test_environment();
    let cluster = Arc::new(RealtimeClusterBridge::default());
    let runtime_a = Arc::new(RealtimeDeliveryRuntime::default());
    let runtime_b = Arc::new(RealtimeDeliveryRuntime::default());
    cluster.bind_node_runtime("node_a", runtime_a.clone());
    cluster.bind_node_runtime("node_b", runtime_b.clone());

    let _ = runtime_a.sync_subscriptions_for_principal_kind(
        "100001",
        "default",
        "1",
        "user",
        "d_pad",
        vec![RealtimeSubscriptionItemInput {
            scope_type: "conversation".into(),
            scope_id: "c_demo".into(),
            event_types: vec!["message.posted".into()],
        }],
    );
    cluster
        .bind_client_route_for_principal_kind(
            "100001",
            "default",
            "1",
            "user",
            "d_pad",
            "node_a",
            None,
            "websocket",
        )
        .expect("route bind should succeed");

    // Compose through the owning governance-backend route crate so the
    // interceptor pipeline receives the real control-plane route manifest; an
    // empty-manifest wrap cannot resolve `/backend/v3/api/control/*` routes.
    let app = scoped_control_app(
        cluster.clone(),
        Arc::new(ops_service::OpsRuntime::from_env()),
        Arc::new(audit_service::AuditRuntime::from_env()),
    );

    let drain_response = app
        .clone()
        .oneshot(
            control_plane_write_request(
                "POST",
                "/backend/v3/api/control/nodes/node_a/drain",
                "1",
                "user",
            )
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .expect("drain request should succeed");
    assert_eq!(drain_response.status(), StatusCode::OK);
    let drain_body = drain_response
        .into_body()
        .collect()
        .await
        .expect("drain body should collect")
        .to_bytes();
    let drain_json: serde_json::Value =
        serde_json::from_slice(&drain_body).expect("drain body should be valid json");
    assert_eq!(drain_json["data"]["nodeId"], "node_a");
    assert_eq!(drain_json["data"]["drainStatus"], "draining");
    assert_eq!(drain_json["data"]["rebalanceState"], "moving_routes");
    assert_eq!(drain_json["data"]["ownedRouteCount"], serde_json::json!("1"));

    let migrate_response = app
        .oneshot(
            control_plane_write_request(
                "POST",
                "/backend/v3/api/control/nodes/node_a/routes/migrate",
                "1",
                "user",
            )
            .header("content-type", "application/json")
            .body(control_plane_json_body(r#"{"targetNodeId":"node_b"}"#))
            .unwrap(),
        )
        .await
        .expect("migrate request should succeed");
    assert_eq!(migrate_response.status(), StatusCode::OK);
    let migrate_body = migrate_response
        .into_body()
        .collect()
        .await
        .expect("migrate body should collect")
        .to_bytes();
    let migrate_json: serde_json::Value =
        serde_json::from_slice(&migrate_body).expect("migrate body should be valid json");
    assert_eq!(migrate_json["data"]["sourceNodeId"], "node_a");
    assert_eq!(migrate_json["data"]["targetNodeId"], "node_b");
    assert_eq!(migrate_json["data"]["migratedRouteCount"], serde_json::json!("1"));
    assert_eq!(migrate_json["data"]["sourceDrainStatus"], "drained");
    assert_eq!(migrate_json["data"]["targetDrainStatus"], "active");

    let migrated_route = cluster
        .resolve_client_route_for_principal_kind("100001", "default", "1", "user", "d_pad")
        .expect("route should exist after migration");
    assert_eq!(migrated_route.owner_node_id, "node_b");
}

#[tokio::test]
async fn test_control_plane_rejects_unknown_node_lifecycle_writes() {
    let app = scoped_control_app_with_cluster(Arc::new(RealtimeClusterBridge::default()));

    let drain_response = app
        .clone()
        .oneshot(
            control_plane_write_request(
                "POST",
                "/backend/v3/api/control/nodes/node_missing/drain",
                "1",
                "user",
            )
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .expect("unknown-node drain request should return response");
    assert_eq!(drain_response.status(), StatusCode::NOT_FOUND);
    let drain_body = drain_response
        .into_body()
        .collect()
        .await
        .expect("unknown-node drain body should collect")
        .to_bytes();
    let drain_json: serde_json::Value =
        serde_json::from_slice(&drain_body).expect("unknown-node drain body should be valid json");
    assert_eq!(drain_json["code"].as_i64(), Some(40401));

    let activate_response = app
        .oneshot(
            control_plane_write_request(
                "POST",
                "/backend/v3/api/control/nodes/node_missing/activate",
                "1",
                "user",
            )
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .expect("unknown-node activate request should return response");
    assert_eq!(activate_response.status(), StatusCode::NOT_FOUND);
    let activate_body = activate_response
        .into_body()
        .collect()
        .await
        .expect("unknown-node activate body should collect")
        .to_bytes();
    let activate_json: serde_json::Value = serde_json::from_slice(&activate_body)
        .expect("unknown-node activate body should be valid json");
    assert_eq!(activate_json["code"].as_i64(), Some(40401));
}

#[tokio::test]
async fn test_control_plane_rejects_migrate_when_source_node_is_not_draining() {
    ensure_test_environment();
    let cluster = Arc::new(RealtimeClusterBridge::default());
    let runtime_a = Arc::new(RealtimeDeliveryRuntime::default());
    let runtime_b = Arc::new(RealtimeDeliveryRuntime::default());
    cluster.bind_node_runtime("node_a", runtime_a);
    cluster.bind_node_runtime("node_b", runtime_b);

    // Same manifest-composed control plane as `gateway_mount` (see the other
    // test): the empty-manifest wrap cannot resolve control-plane routes.
    let app = scoped_control_app(
        cluster.clone(),
        Arc::new(ops_service::OpsRuntime::from_env()),
        Arc::new(audit_service::AuditRuntime::from_env()),
    );

    let migrate_response = app
        .oneshot(
            control_plane_write_request(
                "POST",
                "/backend/v3/api/control/nodes/node_a/routes/migrate",
                "1",
                "user",
            )
            .header("content-type", "application/json")
            .body(control_plane_json_body(r#"{"targetNodeId":"node_b"}"#))
            .unwrap(),
        )
        .await
        .expect("migrate request should return response");
    assert_eq!(migrate_response.status(), StatusCode::CONFLICT);
    let migrate_body = migrate_response
        .into_body()
        .collect()
        .await
        .expect("migrate body should collect")
        .to_bytes();
    let migrate_json: serde_json::Value =
        serde_json::from_slice(&migrate_body).expect("migrate body should be valid json");
    assert_eq!(migrate_json["code"].as_i64(), Some(40901));

    let source = cluster
        .node_lifecycle("node_a")
        .expect("source node lifecycle should remain");
    assert_eq!(source.drain_status, "active");
    assert_eq!(source.rebalance_state, "stable");
}
