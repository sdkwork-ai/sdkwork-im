//! PostgreSQL-backed integration tests for the IM Cloud core.
//!
//! Run from the repository root with the local PostgreSQL profile exported:
//! `cargo test -p im-cloud-service`.
//!
//! Every test uses a fresh random tenant id so the suite can run concurrently
//! against one database without cross-test interference.

use std::sync::Once;

use chrono::{Duration, Utc};
use im_cloud_service::{
    AddMembersRequest, AdminScope, AppScope, CloudService, CreateApplicationRequest,
    CreateCredentialRequest, CreateGroupConversationRequest, CreateUserRequest, IssueTokenRequest,
    MarkReadRequest, SendMessageRequest, TransferOwnerRequest, UpdateApplicationRequest,
    UpdateConversationRequest, UpdateMemberRequest, UpdateUserRequest, UserScope,
    VerifiedServerCredential,
};
use serde_json::json;

fn database_url() -> String {
    if let Ok(url) = std::env::var("SDKWORK_DATABASE_URL")
        && !url.trim().is_empty()
    {
        return url;
    }
    let host = std::env::var("SDKWORK_DATABASE_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port = std::env::var("SDKWORK_DATABASE_PORT").unwrap_or_else(|_| "5432".to_owned());
    let name = std::env::var("SDKWORK_DATABASE_NAME")
        .expect("SDKWORK_DATABASE_NAME is required for cloud integration tests");
    let user = std::env::var("SDKWORK_DATABASE_USERNAME")
        .expect("SDKWORK_DATABASE_USERNAME is required for cloud integration tests");
    let password = std::env::var("SDKWORK_DATABASE_PASSWORD").unwrap_or_default();
    format!("postgres://{user}:{password}@{host}:{port}/{name}?sslmode=disable")
}

fn service() -> CloudService {
    let service = CloudService::from_database_url(&database_url())
        .expect("test PostgreSQL URL must produce a pool");
    static SCHEMA: Once = Once::new();
    SCHEMA.call_once(|| {
        service
            .ensure_cloud_schema()
            .expect("cloud schema migration must apply");
    });
    service
}

fn new_tenant() -> String {
    format!("imcloudtest{}", sdkwork_utils_rust::random_string(18).to_ascii_lowercase())
}

fn admin_for(tenant: &str) -> AdminScope {
    AdminScope::new(tenant, "0")
}

fn create_app(service: &CloudService, admin: &AdminScope, key: &str) -> im_cloud_service::ApplicationView {
    service
        .create_application_sync(
            admin,
            &CreateApplicationRequest {
                app_key: key.to_owned(),
                name: format!("Test App {key}"),
                ..Default::default()
            },
            "tester",
        )
        .expect("application creation")
}

fn create_server_key(
    service: &CloudService,
    admin: &AdminScope,
    app_id: &str,
    environment: &str,
) -> im_cloud_service::CredentialSecretView {
    service
        .create_credential_sync(
            admin,
            app_id,
            environment,
            &CreateCredentialRequest {
                kind: "server".to_owned(),
                name: Some("test server key".to_owned()),
                scopes: None,
                expires_at: None,
            },
            "tester",
        )
        .expect("server key creation")
}

fn app_scope_from_credential(credential: &VerifiedServerCredential) -> AppScope {
    credential.scope.clone()
}

fn create_user(service: &CloudService, app: &AppScope, user_id: &str) -> im_cloud_service::AppUserView {
    service
        .create_user_sync(
            app,
            &CreateUserRequest {
                user_id: user_id.to_owned(),
                nickname: Some(format!("User {user_id}")),
                ..Default::default()
            },
        )
        .expect("user creation")
}

fn issue_token(service: &CloudService, app: &AppScope, user_id: &str) -> im_cloud_service::TokenView {
    service
        .issue_user_token_sync(
            app,
            user_id,
            &IssueTokenRequest {
                device_name: Some("test device".to_owned()),
                device_type: Some("web".to_owned()),
                ..Default::default()
            },
        )
        .expect("token issuance")
}

fn user_scope(app: &AppScope, user_id: &str) -> UserScope {
    UserScope::new(app.clone(), user_id)
}

#[test]
fn application_lifecycle_environments_and_credentials_are_scoped() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app = create_app(&service, &admin, "chat");
    assert_eq!(app.status, "active");
    assert_eq!(app.environments.len(), 3);
    let env_names: Vec<&str> = app.environments.iter().map(|e| e.environment.as_str()).collect();
    assert_eq!(env_names, vec!["development", "test", "production"]);

    // Application keys are unique inside the tenant/org scope.
    let duplicate = service.create_application_sync(
        &admin,
        &CreateApplicationRequest {
            app_key: "chat".to_owned(),
            name: "Duplicate".to_owned(),
            ..Default::default()
        },
        "tester",
    );
    assert!(duplicate.is_err());

    let credential = create_server_key(&service, &admin, &app.application_id, "development");
    assert!(credential.secret.starts_with("imsk_"));
    assert_eq!(credential.credential.kind, "server");
    assert_eq!(credential.credential.status, "active");

    // List must never expose the plaintext secret or its hash.
    let listed = service
        .list_credentials_sync(&admin, &app.application_id, "development")
        .expect("credential list");
    assert_eq!(listed.len(), 1);
    let serialized = serde_json::to_string(&listed).expect("serialize credential list");
    assert!(!serialized.contains(&credential.secret));
    assert!(!serialized.contains("secretHash"));

    // The server key resolves to exactly app + environment.
    let verified = service
        .verify_server_key_sync(&credential.secret)
        .expect("valid server key");
    assert_eq!(verified.scope.application_id, app.application_id);
    assert_eq!(verified.scope.environment, "development");
    assert_eq!(verified.scope.tenant_id, tenant);

    // Last-used telemetry is touched once and throttled on immediate reuse so
    // high-concurrency traffic does not serialize on the credential hot row.
    let first_used = service
        .get_credential_sync(
            &admin,
            &app.application_id,
            "development",
            &credential.credential.credential_id,
        )
        .expect("credential read")
        .last_used_at
        .expect("first verification records lastUsedAt");
    service
        .verify_server_key_sync(&credential.secret)
        .expect("second server key verification");
    let second_used = service
        .get_credential_sync(
            &admin,
            &app.application_id,
            "development",
            &credential.credential.credential_id,
        )
        .expect("credential reread")
        .last_used_at;
    assert_eq!(
        second_used,
        Some(first_used),
        "immediate reuse must not rewrite last_used_at"
    );

    // Client credentials never authenticate server API calls.
    let client_credential = service
        .create_credential_sync(
            &admin,
            &app.application_id,
            "development",
            &CreateCredentialRequest {
                kind: "client".to_owned(),
                ..Default::default()
            },
            "tester",
        )
        .expect("client credential creation");
    assert!(client_credential.secret.starts_with("imck_"));
    assert!(service.verify_server_key_sync(&client_credential.secret).is_err());
    assert!(service.verify_server_key_sync("imsk_wrong.secret").is_err());
    assert!(
        service
            .create_credential_sync(
                &admin,
                &app.application_id,
                "development",
                &CreateCredentialRequest {
                    kind: "server".to_owned(),
                    scopes: Some(vec!["im.server".to_owned(); 65]),
                    ..Default::default()
                },
                "tester",
            )
            .is_err(),
        "credential scope list must stay bounded"
    );

    // Rotation activates a new key and revokes the old key.
    let rotated = service
        .rotate_credential_sync(
            &admin,
            &app.application_id,
            "development",
            &credential.credential.credential_id,
            "tester",
        )
        .expect("credential rotation");
    assert_ne!(rotated.secret, credential.secret);
    assert!(
        service.verify_server_key_sync(&credential.secret).is_err(),
        "old key must be revoked after rotation"
    );
    assert!(service.verify_server_key_sync(&rotated.secret).is_ok());

    // Revocation takes effect immediately.
    service
        .revoke_credential_sync(
            &admin,
            &app.application_id,
            "development",
            &rotated.credential.credential_id,
            "tester",
        )
        .expect("revoke");
    assert!(service.verify_server_key_sync(&rotated.secret).is_err());

    // Updates cannot escape the application scope and disabling is explicit.
    let updated = service
        .update_application_sync(
            &admin,
            &app.application_id,
            &UpdateApplicationRequest {
                name: Some("Renamed".to_owned()),
                status: Some("disabled".to_owned()),
                ..Default::default()
            },
            "tester",
        )
        .expect("application update");
    assert_eq!(updated.name, "Renamed");
    assert_eq!(updated.status, "disabled");
    assert!(updated.disabled_at.is_some());

    // Another tenant cannot see this application.
    let other_tenant = new_tenant();
    let other_admin = admin_for(&other_tenant);
    assert!(service.get_application_sync(&other_admin, &app.application_id).is_err());
}

#[test]
fn application_users_tokens_devices_and_sessions_fail_closed() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app = create_app(&service, &admin, "app");
    let credential = create_server_key(&service, &admin, &app.application_id, "production");
    let app = app_scope_from_credential(
        &service.verify_server_key_sync(&credential.secret).expect("verify"),
    );

    let user = create_user(&service, &app, "user-1");
    assert_eq!(user.user_id, "user-1");
    assert_eq!(user.status, "active");
    // Same business id is allowed in another application.
    let app2 = create_app(&service, &admin, "app2");
    let app2_scope = AppScope::new(&tenant, "0", &app2.application_id, "production");
    assert!(create_user(&service, &app2_scope, "user-1").status == "active");

    let token = issue_token(&service, &app, "user-1");
    assert!(token.token.starts_with("imut."));
    let verified = service
        .verify_user_token_sync(&token.token)
        .expect("valid user token");
    assert_eq!(verified.scope.user_id, "user-1");
    assert_eq!(verified.scope.app.application_id, app.application_id);
    assert_eq!(verified.session_id, token.session_id);

    // A token is bound to its device; revoking one device kills its sessions.
    let second = issue_token_with_device(&service, &app, "user-1", "device-2");
    assert_ne!(second.device_id, token.device_id);
    assert!(service.verify_user_token_sync(&second.token).is_ok());
    service
        .revoke_device_sync(&user_scope(&app, "user-1"), &second.device_id)
        .expect("revoke device");
    assert!(service.verify_user_token_sync(&second.token).is_err());
    assert!(service.verify_user_token_sync(&token.token).is_ok());

    // Session revocation is independent of the device.
    service
        .revoke_session_sync(&user_scope(&app, "user-1"), &token.session_id)
        .expect("revoke session");
    assert!(service.verify_user_token_sync(&token.token).is_err());

    // Disabled users cannot receive new tokens or keep using old ones.
    let fresh = issue_token(&service, &app, "user-1");
    assert!(service.verify_user_token_sync(&fresh.token).is_ok());
    service
        .update_user_sync(
            &app,
            "user-1",
            &UpdateUserRequest {
                status: Some("disabled".to_owned()),
                ..Default::default()
            },
        )
        .expect("disable user");
    assert!(service.verify_user_token_sync(&fresh.token).is_err());
    assert!(service.issue_user_token_sync(&app, "user-1", &IssueTokenRequest::default()).is_err());

    // A token minted for one application cannot be used for another.
    let other_scope = AppScope::new(&tenant, "0", &app2.application_id, "production");
    let app2_user = create_user(&service, &other_scope, "user-2");
    let app2_token = issue_token(&service, &other_scope, &app2_user.user_id);
    let verified_other = service
        .verify_user_token_sync(&app2_token.token)
        .expect("token for other app");
    assert_eq!(verified_other.scope.app.application_id, app2.application_id);
    assert!(verified_other.scope.user_id == "user-2");

    // Tampering with the payload invalidates the signature.
    let tampered = format!("{}x", fresh.token);
    assert!(service.verify_user_token_sync(&tampered).is_err());
    assert!(service.verify_user_token_sync("not-a-token").is_err());
}

fn issue_token_with_device(
    service: &CloudService,
    app: &AppScope,
    user_id: &str,
    device_id: &str,
) -> im_cloud_service::TokenView {
    service
        .issue_user_token_sync(
            app,
            user_id,
            &IssueTokenRequest {
                device_id: Some(device_id.to_owned()),
                ..Default::default()
            },
        )
        .expect("token issuance with device")
}

#[test]
fn direct_conversation_messages_idempotency_unread_and_sync() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "imapp");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = app_scope_from_credential(
        &service.verify_server_key_sync(&credential.secret).expect("verify"),
    );
    create_user(&service, &app, "alice");
    create_user(&service, &app, "bob");
    let alice = user_scope(&app, "alice");
    let bob = user_scope(&app, "bob");

    let first = service
        .create_direct_conversation_sync(&alice, "bob")
        .expect("direct conversation");
    let again = service
        .create_direct_conversation_sync(&alice, "bob")
        .expect("direct conversation is idempotent");
    assert_eq!(first.conversation_id, again.conversation_id);
    assert_eq!(first.conversation_type, "direct");
    assert_eq!(first.peer_user_id.as_deref(), Some("bob"));
    assert_eq!(again.peer_user_id.as_deref(), Some("bob"));
    assert!(service.create_direct_conversation_sync(&alice, "alice").is_err());
    let bob_created_events = service
        .list_sync_events_sync(&bob, 0, 100)
        .expect("bob conversation created events");
    assert_eq!(
        bob_created_events
            .items
            .iter()
            .filter(|event| {
                event.event_type == "conversation.created"
                    && event.conversation_id.as_deref() == Some(first.conversation_id.as_str())
            })
            .count(),
        1,
        "creating a direct conversation emits one created event; reopening is idempotent"
    );

    let send = SendMessageRequest {
        message_type: "text".to_owned(),
        payload: Some(json!({"text": "hello bob"})),
        client_msg_id: Some("client-1".to_owned()),
        ..Default::default()
    };
    let message = service
        .send_message_sync(&app, &first.conversation_id, "user", Some("alice"), &send)
        .expect("send message");
    assert_eq!(message.message_seq, "1");
    assert_eq!(message.status, "accepted");
    let retried = service
        .send_message_sync(&app, &first.conversation_id, "user", Some("alice"), &send)
        .expect("idempotent retry");
    assert_eq!(retried.message_id, message.message_id);
    assert_eq!(retried.message_seq, "1");

    // The sender can edit the message inside the edit window.
    let edited = service
        .edit_message_sync(
            &alice,
            &first.conversation_id,
            &message.message_id,
            &im_cloud_service::EditMessageRequest {
                message_type: Some("text".to_owned()),
                payload: Some(json!({"text": "hello bob (edited)"})),
            },
        )
        .expect("edit message");
    assert_eq!(edited.status, "edited");
    assert_eq!(edited.payload, json!({"text": "hello bob (edited)"}));
    assert!(edited.edited_at.is_some());
    // Another member cannot edit someone else's message.
    assert!(
        service
            .edit_message_sync(
                &bob,
                &first.conversation_id,
                &message.message_id,
                &im_cloud_service::EditMessageRequest {
                    message_type: None,
                    payload: Some(json!({"text": "hijacked"})),
                },
            )
            .is_err()
    );
    // Edit requires a payload and cannot change the message type.
    assert!(
        service
            .edit_message_sync(
                &alice,
                &first.conversation_id,
                &message.message_id,
                &im_cloud_service::EditMessageRequest::default(),
            )
            .is_err()
    );

    let bob_inbox = service
        .list_conversations_sync(&bob, 30, None)
        .expect("inbox");
    assert_eq!(bob_inbox.items.len(), 1);
    assert_eq!(bob_inbox.items[0].unread_count, "1");
    assert_eq!(bob_inbox.items[0].last_message_id.as_deref(), Some(message.message_id.as_str()));
    let alice_inbox = service.list_conversations_sync(&alice, 30, None).expect("inbox");
    assert_eq!(alice_inbox.items[0].unread_count, "1");

    let read = service
        .mark_read_sync(
            &bob,
            &first.conversation_id,
            &MarkReadRequest {
                read_seq: "1".to_owned(),
            },
        )
        .expect("mark read");
    assert_eq!(read.read_seq, "1");
    let bob_inbox = service.list_conversations_sync(&bob, 30, None).expect("inbox");
    assert_eq!(bob_inbox.items[0].unread_count, "0");

    // The sender can page history; the idempotent retry did not create a row.
    let page = service
        .list_messages_sync(&alice, &first.conversation_id, 30, None, None)
        .expect("history");
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].message_id, message.message_id);

    // Per-user sync events let a second device catch up.
    let events = service.list_sync_events_sync(&bob, 0, 100).expect("sync events");
    assert!(events.items.iter().any(|event| event.event_type == "message.created"));
    assert!(events.items.iter().any(|event| event.event_type == "message.edited"));
    assert!(events.items.iter().any(|event| event.event_type == "conversation.read"));
    let next = service.list_sync_events_sync(&bob, 100, 100).expect("sync events");
    assert!(next.items.is_empty());
    assert_eq!(next.page_info.next_cursor.as_deref(), Some("100"));

    // Pinning/muting is per-user and returns to the inbox view.
    let prefs = service
        .set_conversation_preferences_sync(
            &alice,
            &first.conversation_id,
            &im_cloud_service::ConversationPreferencesRequest {
                pinned: Some(true),
                muted: Some(true),
                hidden: None,
            },
        )
        .expect("preferences");
    assert!(prefs.pinned && prefs.muted);
    let inbox = service.list_conversations_sync(&alice, 30, None).expect("inbox");
    assert!(inbox.items[0].pinned);
    assert!(inbox.items[0].muted);

    // Hidden conversations leave the inbox but remain addressable.
    service
        .set_conversation_preferences_sync(
            &alice,
            &first.conversation_id,
            &im_cloud_service::ConversationPreferencesRequest {
                hidden: Some(true),
                ..Default::default()
            },
        )
        .expect("hide");
    let inbox = service.list_conversations_sync(&alice, 30, None).expect("inbox");
    assert!(inbox.items.is_empty());
    assert!(service.get_conversation_sync(&alice, &first.conversation_id).is_ok());

    // Recall by sender hides the payload in views.
    let recalled = service
        .recall_message_sync(&alice, &first.conversation_id, &message.message_id)
        .expect("recall");
    assert_eq!(recalled.status, "recalled");
    assert_eq!(recalled.payload, json!({}));
    let page = service
        .list_messages_sync(&alice, &first.conversation_id, 30, None, None)
        .expect("history");
    assert_eq!(page.items[0].payload, json!({}));
    let events = service.list_sync_events_sync(&bob, 0, 100).expect("sync events");
    assert!(events.items.iter().any(|event| event.event_type == "message.recalled"));

    // Usage counts one accepted message even though the send was retried.
    let usage = service
        .usage_summary_sync(&app, Some(&Utc::now().format("%Y-%m").to_string()))
        .expect("usage");
    let accepted = usage
        .metrics
        .iter()
        .find(|metric| metric.metric == "message_accepted")
        .expect("message usage metric");
    assert_eq!(accepted.quantity, "1");
}

#[test]
fn group_membership_rules_and_role_enforcement() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "group");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "development");
    let app = app_scope_from_credential(
        &service.verify_server_key_sync(&credential.secret).expect("verify"),
    );
    for user in ["owner", "admin", "member", "outsider"] {
        create_user(&service, &app, user);
    }
    let owner = user_scope(&app, "owner");

    // Client creation cannot forge a different owner.
    let forged = service.create_group_conversation_sync(
        &owner,
        &CreateGroupConversationRequest {
            name: "Squad".to_owned(),
            member_user_ids: vec!["member".to_owned()],
            owner_user_id: Some("member".to_owned()),
            ..Default::default()
        },
        false,
    );
    assert!(forged.is_err());

    let group = service
        .create_group_conversation_sync(
            &owner,
            &CreateGroupConversationRequest {
                name: "Squad".to_owned(),
                member_user_ids: vec!["member".to_owned()],
                ..Default::default()
            },
            false,
        )
        .expect("group creation");
    assert_eq!(group.conversation_type, "group");
    assert_eq!(group.owner_user_id.as_deref(), Some("owner"));
    assert_eq!(group.member_count, 2);
    let group_member_events = service
        .list_sync_events_sync(&user_scope(&app, "member"), 0, 100)
        .expect("group member created events");
    assert!(group_member_events.items.iter().any(|event| {
        event.event_type == "conversation.created"
            && event.conversation_id.as_deref() == Some(group.conversation_id.as_str())
            && event.payload["conversationType"] == json!("group")
    }));

    // A regular member cannot add members or update the group.
    let member = user_scope(&app, "member");
    assert!(
        service
            .add_members_sync(
                &member,
                &group.conversation_id,
                &AddMembersRequest {
                    user_ids: vec!["outsider".to_owned()],
                },
            )
            .is_err()
    );
    assert!(
        service
            .update_conversation_sync(
                &member,
                &group.conversation_id,
                &UpdateConversationRequest {
                    name: Some("Hacked".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );

    // The owner adds a member and promotes them to admin.
    let updated = service
        .add_members_sync(
            &owner,
            &group.conversation_id,
            &AddMembersRequest {
                user_ids: vec!["admin".to_owned()],
            },
        )
        .expect("add member");
    assert_eq!(updated.member_count, 3);
    service
        .update_member_sync(
            &owner,
            &group.conversation_id,
            "admin",
            &UpdateMemberRequest {
                role: Some("admin".to_owned()),
                ..Default::default()
            },
        )
        .expect("promote admin");
    let admin_scope = user_scope(&app, "admin");
    let updated = service
        .add_members_sync(
            &admin_scope,
            &group.conversation_id,
            &AddMembersRequest {
                user_ids: vec!["outsider".to_owned()],
            },
        )
        .expect("admin can add members");
    assert_eq!(updated.member_count, 4);
    // An admin cannot remove another admin.
    assert!(
        service
            .remove_member_sync(&admin_scope, &group.conversation_id, "admin")
            .is_err()
    );
    // An admin cannot remove the owner.
    assert!(
        service
            .remove_member_sync(&admin_scope, &group.conversation_id, "owner")
            .is_err()
    );

    // The owner cannot leave without transferring ownership or dissolving.
    assert!(service.leave_conversation_sync(&owner, &group.conversation_id).is_err());
    service
        .transfer_owner_sync(
            &owner,
            &group.conversation_id,
            &TransferOwnerRequest {
                new_owner_user_id: "member".to_owned(),
            },
        )
        .expect("transfer ownership");
    let transferred = service
        .get_conversation_sync(&owner, &group.conversation_id)
        .expect("conversation");
    assert_eq!(transferred.owner_user_id.as_deref(), Some("member"));

    // Old owner can now leave; member can dissolve as new owner.
    service
        .leave_conversation_sync(&owner, &group.conversation_id)
        .expect("leave after transfer");
    let leave_events = service
        .list_sync_events_sync(&admin_scope, 0, 200)
        .expect("remaining member events after leave");
    assert!(leave_events.items.iter().any(|event| {
        event.event_type == "conversation.member_left"
            && event.conversation_id.as_deref() == Some(group.conversation_id.as_str())
            && event.payload["userId"] == json!("owner")
    }));
    let member_scope = user_scope(&app, "member");
    service
        .dissolve_conversation_sync(&member_scope, &group.conversation_id)
        .expect("dissolve as owner");
    assert!(service.list_conversations_sync(&member_scope, 30, None).expect("inbox").items.is_empty());
    assert!(
        service
            .send_message_sync(
                &app,
                &group.conversation_id,
                "system",
                None,
                &SendMessageRequest {
                    message_type: "text".to_owned(),
                    payload: Some(json!({"text": "after dissolve"})),
                    ..Default::default()
                },
            )
            .is_err()
    );
}

#[test]
fn application_and_environment_isolation_is_strict() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_a = create_app(&service, &admin, "appa");
    let app_b = create_app(&service, &admin, "appb");
    let key_a = create_server_key(&service, &admin, &app_a.application_id, "development");
    let key_b = create_server_key(&service, &admin, &app_b.application_id, "development");
    let key_a_prod = create_server_key(&service, &admin, &app_a.application_id, "production");
    let scope_a = service.verify_server_key_sync(&key_a.secret).expect("verify a").scope;
    let scope_b = service.verify_server_key_sync(&key_b.secret).expect("verify b").scope;
    let scope_a_prod = service
        .verify_server_key_sync(&key_a_prod.secret)
        .expect("verify a prod")
        .scope;
    assert_ne!(scope_a.application_id, scope_b.application_id);

    create_user(&service, &scope_a, "shared-id");
    create_user(&service, &scope_b, "shared-id");
    create_user(&service, &scope_a_prod, "shared-id");
    let list_a = service.list_users_sync(&scope_a, 50, None, None).expect("list a");
    assert_eq!(list_a.items.len(), 1);
    let list_b = service.list_users_sync(&scope_b, 50, None, None).expect("list b");
    assert_eq!(list_b.items.len(), 1);
    let list_prod = service
        .list_users_sync(&scope_a_prod, 50, None, None)
        .expect("list prod");
    assert_eq!(list_prod.items.len(), 1);

    create_user(&service, &scope_a, "alice");
    create_user(&service, &scope_a, "bob");
    let alice_a = user_scope(&scope_a, "alice");
    let conversation = service
        .create_direct_conversation_sync(&alice_a, "bob")
        .expect("conversation in a");
    service
        .send_message_sync(
            &scope_a,
            &conversation.conversation_id,
            "user",
            Some("alice"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "only in a"})),
                ..Default::default()
            },
        )
        .expect("send in a");

    // The same conversation id does not resolve under another app or env.
    let alice_b = UserScope::new(scope_b.clone(), "alice");
    assert!(
        service
            .get_conversation_sync(&alice_b, &conversation.conversation_id)
            .is_err()
    );
    let alice_a_prod = UserScope::new(scope_a_prod.clone(), "alice");
    assert!(
        service
            .get_conversation_sync(&alice_a_prod, &conversation.conversation_id)
            .is_err()
    );
    assert!(
        service
            .get_message_sync(&scope_b, &conversation.conversation_id, "any")
            .is_err()
    );
    assert!(
        service
            .get_conversation_for_app_sync(&scope_b, &conversation.conversation_id)
            .is_err()
    );

    // Usage is isolated by scope.
    let usage = service
        .usage_summary_sync(&scope_a, Some(&Utc::now().format("%Y-%m").to_string()))
        .expect("usage a");
    assert_eq!(
        usage
            .metrics
            .iter()
            .find(|metric| metric.metric == "message_accepted")
            .map(|metric| metric.quantity.as_str()),
        Some("1")
    );
    let usage_b = service
        .usage_summary_sync(&scope_b, Some(&Utc::now().format("%Y-%m").to_string()))
        .expect("usage b");
    assert!(usage_b.metrics.is_empty());
}

#[test]
fn user_updates_validation_and_list_cursor() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "users");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = service.verify_server_key_sync(&credential.secret).expect("verify").scope;

    create_user(&service, &app, "u1");
    create_user(&service, &app, "u2");
    create_user(&service, &app, "u3");

    let page_one = service.list_users_sync(&app, 2, None, None).expect("page one");
    assert_eq!(page_one.items.len(), 2);
    let cursor = page_one
        .page_info
        .next_cursor
        .clone()
        .expect("page one returns an encoded next cursor");
    let page_two = service
        .list_users_sync(&app, 2, Some(&cursor), None)
        .expect("page two");
    assert_eq!(page_two.items.len(), 1);
    assert_eq!(page_two.items[0].user_id, "u3");

    // Platform linkage ids are trimmed and bounded; control characters are
    // rejected before storage.
    let linked = service
        .create_user_sync(
            &app,
            &CreateUserRequest {
                user_id: "linked".to_owned(),
                platform_user_id: Some("  crm-user-42  ".to_owned()),
                ..Default::default()
            },
        )
        .expect("linked user");
    assert_eq!(linked.platform_user_id.as_deref(), Some("crm-user-42"));
    assert!(
        service
            .create_user_sync(
                &app,
                &CreateUserRequest {
                    user_id: "bad-platform-length".to_owned(),
                    platform_user_id: Some("x".repeat(129)),
                    ..Default::default()
                },
            )
            .is_err()
    );
    assert!(
        service
            .create_user_sync(
                &app,
                &CreateUserRequest {
                    user_id: "bad-platform-control".to_owned(),
                    platform_user_id: Some("bad\nlink".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );

    let updated = service
        .update_user_sync(
            &app,
            "u1",
            &UpdateUserRequest {
                nickname: Some("New name".to_owned()),
                tags: Some(vec!["vip".to_owned(), "beta".to_owned()]),
                profile: Some(json!({"city": "Shanghai"})),
                ..Default::default()
            },
        )
        .expect("update user");
    assert_eq!(updated.nickname, "New name");
    assert_eq!(updated.tags, vec!["beta".to_owned(), "vip".to_owned()]);
    assert_eq!(updated.profile, json!({"city": "Shanghai"}));

    // User list hydrates profile payload from the detail table after ordering
    // and limiting the hot-row page.
    let hydrated_page = service
        .list_users_sync(&app, 10, None, Some("active"))
        .expect("hydrated user list");
    let hydrated_u1 = hydrated_page
        .items
        .iter()
        .find(|user| user.user_id == "u1")
        .expect("u1 listed");
    assert_eq!(hydrated_u1.tags, vec!["beta".to_owned(), "vip".to_owned()]);
    assert_eq!(hydrated_u1.profile, json!({"city": "Shanghai"}));

    // Updating a missing user fails without committing a stray sync event.
    assert!(service.update_user_sync(&app, "ghost", &UpdateUserRequest {
        nickname: Some("Ghost".to_owned()),
        ..Default::default()
    })
    .is_err());
    let ghost_events = service
        .list_sync_events_sync(&user_scope(&app, "ghost"), 0, 50)
        .expect("ghost sync events");
    assert!(
        ghost_events.items.is_empty(),
        "failed update must not emit a sync event"
    );

    // Invalid values are rejected with client errors.
    assert!(
        service
            .create_user_sync(
                &app,
                &CreateUserRequest {
                    user_id: "bad user id".to_owned(),
                    ..Default::default()
                },
            )
            .is_err()
    );
    assert!(service.update_user_sync(&app, "u1", &UpdateUserRequest {
        status: Some("deleted".to_owned()),
        ..Default::default()
    })
    .is_err());

    // Deactivation revokes active sessions and blocks new token issuance. If
    // the profile is reactivated later, previously issued device tokens stay
    // revoked and the device must obtain a fresh token.
    let u2_token = issue_token(&service, &app, "u2");
    assert!(service.verify_user_token_sync(&u2_token.token).is_ok());
    service
        .update_user_sync(
            &app,
            "u2",
            &UpdateUserRequest {
                status: Some("deactivated".to_owned()),
                ..Default::default()
            },
        )
        .expect("deactivate");
    assert!(service.verify_user_token_sync(&u2_token.token).is_err());
    assert!(service.issue_user_token_sync(&app, "u2", &IssueTokenRequest::default()).is_err());
    let reactivated = service
        .update_user_sync(
            &app,
            "u2",
            &UpdateUserRequest {
                status: Some("active".to_owned()),
                ..Default::default()
            },
        )
        .expect("reactivate");
    assert_eq!(reactivated.status, "active");
    assert!(
        service.verify_user_token_sync(&u2_token.token).is_err(),
        "reactivating a user must not resurrect an old revocable session token"
    );
    let fresh_token = issue_token(&service, &app, "u2");
    assert!(service.verify_user_token_sync(&fresh_token.token).is_ok());

    // Expired credential can be created only in the future and enforces expiry.
    let expired = service.create_credential_sync(
        &admin,
        &app_record.application_id,
        "test",
        &CreateCredentialRequest {
            kind: "server".to_owned(),
            expires_at: Some(Utc::now() - Duration::hours(1)),
            ..Default::default()
        },
        "tester",
    );
    assert!(expired.is_err());
}

#[test]
fn large_group_batch_fanout_membership_and_inbox_hydration() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "scale");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "development");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify"),
    );
    let member_ids: Vec<String> = (0..60).map(|index| format!("member-{index:03}")).collect();
    for user_id in &member_ids {
        create_user(&service, &app, user_id);
    }
    let owner = user_scope(&app, &member_ids[0]);

    let group = service
        .create_group_conversation_sync(
            &owner,
            &CreateGroupConversationRequest {
                name: "Scale Group".to_owned(),
                member_user_ids: member_ids[1..].to_vec(),
                ..Default::default()
            },
            false,
        )
        .expect("large group creation");
    assert_eq!(group.member_count, 60);
    let members = service
        .list_members_sync(&owner, &group.conversation_id, 100, None)
        .expect("member list");
    assert_eq!(members.items.len(), 60);

    // Direct-conversation inbox hydration resolves peerUserId for the page in
    // one batch query rather than one query per conversation.
    let direct = service
        .create_direct_conversation_sync(&owner, &member_ids[1])
        .expect("direct conversation");
    let owner_inbox = service
        .list_conversations_sync(&owner, 30, None)
        .expect("owner inbox");
    let direct_view = owner_inbox
        .items
        .iter()
        .find(|item| item.conversation_id == direct.conversation_id)
        .expect("direct conversation in owner inbox");
    assert_eq!(
        direct_view.peer_user_id.as_deref(),
        Some(member_ids[1].as_str())
    );
    let peer = user_scope(&app, &member_ids[1]);
    let peer_inbox = service
        .list_conversations_sync(&peer, 30, None)
        .expect("peer inbox");
    let peer_direct = peer_inbox
        .items
        .iter()
        .find(|item| item.conversation_id == direct.conversation_id)
        .expect("direct conversation in peer inbox");
    assert_eq!(
        peer_direct.peer_user_id.as_deref(),
        Some(member_ids[0].as_str())
    );

    // One group message must append a complete sync event for every joined
    // member through the set-based fan-out.
    let message = service
        .send_message_sync(
            &app,
            &group.conversation_id,
            "user",
            Some(&member_ids[0]),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "hello group"})),
                client_msg_id: Some("scale-message-1".to_owned()),
                ..Default::default()
            },
        )
        .expect("send group message");
    for user_id in &member_ids {
        let scope = user_scope(&app, user_id);
        let events = service
            .list_sync_events_sync(&scope, 0, 200)
            .expect("sync events");
        let created = events
            .items
            .iter()
            .find(|event| event.message_id.as_deref() == Some(message.message_id.as_str()))
            .expect("message.created event for every member");
        assert_eq!(created.event_type, "message.created");
        assert_eq!(created.payload["messageId"], json!(message.message_id));
    }

    // Batch membership addition validates and inserts all targets and emits
    // one member_joined event for each newly added user.
    let added_ids: Vec<String> = (0..20).map(|index| format!("added-{index:03}")).collect();
    for user_id in &added_ids {
        create_user(&service, &app, user_id);
    }
    let updated = service
        .add_members_sync(
            &owner,
            &group.conversation_id,
            &AddMembersRequest {
                user_ids: added_ids.clone(),
            },
        )
        .expect("batch add members");
    assert_eq!(updated.member_count, 80);
    for user_id in &added_ids {
        let scope = user_scope(&app, user_id);
        let events = service
            .list_sync_events_sync(&scope, 0, 200)
            .expect("added member events");
        assert!(events.items.iter().any(|event| {
            event.event_type == "conversation.member_joined"
                && event.conversation_id.as_deref() == Some(group.conversation_id.as_str())
        }));
    }

    // Repeating mark-read at the same sequence is a no-op and must not append
    // duplicate conversation.read sync events.
    let reader = user_scope(&app, &member_ids[1]);
    service
        .mark_read_sync(
            &reader,
            &group.conversation_id,
            &MarkReadRequest {
                read_seq: message.message_seq.clone(),
            },
        )
        .expect("mark read");
    let after_first = service
        .list_sync_events_sync(&reader, 0, 200)
        .expect("events after first mark read");
    service
        .mark_read_sync(
            &reader,
            &group.conversation_id,
            &MarkReadRequest {
                read_seq: message.message_seq.clone(),
            },
        )
        .expect("repeat mark read");
    let after_second = service
        .list_sync_events_sync(&reader, 0, 200)
        .expect("events after repeated mark read");
    assert_eq!(
        after_first.items.len(),
        after_second.items.len(),
        "repeated mark-read at an unchanged cursor must not emit another event"
    );
}

#[test]
fn conversation_member_controls_and_validation_edges() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "controls");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify"),
    );
    for user in ["owner", "admin", "member", "extra", "inactive"] {
        create_user(&service, &app, user);
    }
    service
        .update_user_sync(
            &app,
            "inactive",
            &UpdateUserRequest {
                status: Some("disabled".to_owned()),
                ..Default::default()
            },
        )
        .expect("disable user");
    let owner = user_scope(&app, "owner");
    let admin_scope = user_scope(&app, "admin");
    let member = user_scope(&app, "member");

    // Invalid group bounds and inactive/missing targets are rejected.
    assert!(
        service
            .create_group_conversation_sync(
                &owner,
                &CreateGroupConversationRequest {
                    name: "Bad".to_owned(),
                    member_user_ids: vec!["member".to_owned()],
                    max_members: Some(1),
                    ..Default::default()
                },
                false,
            )
            .is_err()
    );
    let group = service
        .create_group_conversation_sync(
            &owner,
            &CreateGroupConversationRequest {
                name: "Ops".to_owned(),
                member_user_ids: vec!["admin".to_owned(), "member".to_owned()],
                ..Default::default()
            },
            false,
        )
        .expect("group creation");
    assert!(
        service
            .add_members_sync(
                &owner,
                &group.conversation_id,
                &AddMembersRequest {
                    user_ids: vec!["ghost".to_owned()],
                },
            )
            .is_err()
    );
    assert!(
        service
            .add_members_sync(
                &owner,
                &group.conversation_id,
                &AddMembersRequest {
                    user_ids: vec!["inactive".to_owned()],
                },
            )
            .is_err()
    );

    // Owner/admin metadata updates; regular members are rejected.
    let renamed = service
        .update_conversation_sync(
            &owner,
            &group.conversation_id,
            &UpdateConversationRequest {
                name: Some("Ops Renamed".to_owned()),
                announcement: Some("hello".to_owned()),
                ..Default::default()
            },
        )
        .expect("owner updates conversation");
    assert_eq!(renamed.name, "Ops Renamed");
    assert_eq!(renamed.announcement, "hello");
    let admin_update_events = service
        .list_sync_events_sync(&admin_scope, 0, 200)
        .expect("group update sync events");
    assert!(admin_update_events.items.iter().any(|event| {
        event.event_type == "conversation.updated"
            && event.conversation_id.as_deref() == Some(group.conversation_id.as_str())
            && event.payload["updatedBy"] == json!("owner")
    }));
    assert!(
        service
            .update_conversation_sync(
                &member,
                &group.conversation_id,
                &UpdateConversationRequest {
                    name: Some("No".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );
    let direct = service
        .create_direct_conversation_sync(&owner, "extra")
        .expect("direct conversation");
    assert!(
        service
            .update_conversation_sync(
                &owner,
                &direct.conversation_id,
                &UpdateConversationRequest {
                    name: Some("Direct".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );

    // Member self-service nickname; cross-member edits require admin rights.
    let self_updated = service
        .update_member_sync(
            &member,
            &group.conversation_id,
            "member",
            &UpdateMemberRequest {
                nickname: Some("Member Nick".to_owned()),
                ..Default::default()
            },
        )
        .expect("member updates own nickname");
    assert_eq!(self_updated.nickname.as_deref(), Some("Member Nick"));
    assert!(
        service
            .update_member_sync(
                &member,
                &group.conversation_id,
                "admin",
                &UpdateMemberRequest {
                    nickname: Some("Hack".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );

    // Only the owner changes roles; owner membership itself is immutable.
    let promoted = service
        .update_member_sync(
            &owner,
            &group.conversation_id,
            "admin",
            &UpdateMemberRequest {
                role: Some("admin".to_owned()),
                ..Default::default()
            },
        )
        .expect("owner promotes admin");
    assert_eq!(promoted.role, "admin");
    assert!(
        service
            .update_member_sync(
                &admin_scope,
                &group.conversation_id,
                "member",
                &UpdateMemberRequest {
                    role: Some("admin".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );
    assert!(
        service
            .update_member_sync(
                &admin_scope,
                &group.conversation_id,
                "owner",
                &UpdateMemberRequest {
                    nickname: Some("Owner".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );
    assert!(
        service
            .update_member_sync(
                &owner,
                &group.conversation_id,
                "admin",
                &UpdateMemberRequest {
                    role: Some("owner".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );

    // Administrators can nickname/mute members; members cannot mute others.
    let muted = service
        .update_member_sync(
            &admin_scope,
            &group.conversation_id,
            "member",
            &UpdateMemberRequest {
                nickname: Some("Muted".to_owned()),
                muted_until: Some(Utc::now() + Duration::hours(1)),
                ..Default::default()
            },
        )
        .expect("admin controls member");
    assert_eq!(muted.nickname.as_deref(), Some("Muted"));
    assert!(muted.muted_until.is_some());
    // A muted member cannot send messages into the conversation, and receives
    // a member_updated sync event so other devices refresh role/nickname/mute
    // state without rescanning members.
    assert!(
        service
            .send_message_sync(
                &app,
                &group.conversation_id,
                "user",
                Some("member"),
                &SendMessageRequest {
                    message_type: "text".to_owned(),
                    payload: Some(json!({"text": "blocked while muted"})),
                    ..Default::default()
                },
            )
            .is_err()
    );
    let member_update_events = service
        .list_sync_events_sync(&member, 0, 200)
        .expect("member update sync events");
    assert!(member_update_events.items.iter().any(|event| {
        event.event_type == "conversation.member_updated"
            && event.conversation_id.as_deref() == Some(group.conversation_id.as_str())
            && event.payload["userId"] == json!("member")
            && event.payload["nickname"] == json!("Muted")
            && event.payload["mutedUntil"].is_string()
    }));
    assert!(
        service
            .update_member_sync(
                &member,
                &group.conversation_id,
                "admin",
                &UpdateMemberRequest {
                    muted_until: Some(Utc::now() + Duration::hours(1)),
                    ..Default::default()
                },
            )
            .is_err()
    );

    // Duplicate targets are deduplicated; admin removes only regular members.
    let added = service
        .add_members_sync(
            &owner,
            &group.conversation_id,
            &AddMembersRequest {
                user_ids: vec!["extra".to_owned(), "extra".to_owned()],
            },
        )
        .expect("add extra");
    assert_eq!(added.member_count, 4);
    let removed_extra = service
        .remove_member_sync(&admin_scope, &group.conversation_id, "extra")
        .expect("admin removes regular member");
    assert_eq!(removed_extra.member_count, 3);
    assert!(
        service
            .remove_member_sync(&admin_scope, &group.conversation_id, "admin")
            .is_err()
    );
    assert!(
        service
            .remove_member_sync(&admin_scope, &group.conversation_id, "owner")
            .is_err()
    );
    assert!(
        service
            .remove_member_sync(&member, &group.conversation_id, "admin")
            .is_err()
    );
    let removed_admin = service
        .remove_member_sync(&owner, &group.conversation_id, "admin")
        .expect("owner removes admin");
    assert_eq!(removed_admin.member_count, 2);
}

#[test]
fn message_history_cursors_server_send_and_recall_permissions() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "messages");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify"),
    );
    for user in ["owner", "member", "outsider"] {
        create_user(&service, &app, user);
    }
    let owner = user_scope(&app, "owner");
    let member = user_scope(&app, "member");
    let outsider = user_scope(&app, "outsider");
    let group = service
        .create_group_conversation_sync(
            &owner,
            &CreateGroupConversationRequest {
                name: "History".to_owned(),
                member_user_ids: vec!["member".to_owned()],
                ..Default::default()
            },
            false,
        )
        .expect("group creation");
    for index in 1..=4 {
        service
            .send_message_sync(
                &app,
                &group.conversation_id,
                "user",
                Some("owner"),
                &SendMessageRequest {
                    message_type: "text".to_owned(),
                    payload: Some(json!({"text": format!("message-{index}")})),
                    client_msg_id: Some(format!("msg-{index}")),
                    ..Default::default()
                },
            )
            .expect("send history message");
    }

    // Latest page returns the newest items in chronological order with a
    // usable before cursor and an after cursor for newer messages.
    let newest = service
        .list_messages_sync(&owner, &group.conversation_id, 2, None, None)
        .expect("latest page");
    let newest_seqs: Vec<&str> = newest
        .items
        .iter()
        .map(|message| message.message_seq.as_str())
        .collect();
    assert_eq!(newest_seqs, vec!["3", "4"]);
    assert!(newest.page_info.has_more);
    assert_eq!(newest.page_info.next_cursor.as_deref(), Some("3"));
    assert_eq!(newest.next_after_seq.as_deref(), Some("4"));
    let older = service
        .list_messages_sync(&owner, &group.conversation_id, 2, Some(3), None)
        .expect("older page");
    let older_seqs: Vec<&str> = older
        .items
        .iter()
        .map(|message| message.message_seq.as_str())
        .collect();
    assert_eq!(older_seqs, vec!["1", "2"]);
    assert!(!older.page_info.has_more);
    let newer = service
        .list_messages_sync(&member, &group.conversation_id, 2, None, Some(2))
        .expect("after cursor page");
    let newer_seqs: Vec<&str> = newer
        .items
        .iter()
        .map(|message| message.message_seq.as_str())
        .collect();
    assert_eq!(newer_seqs, vec!["3", "4"]);
    assert_eq!(newer.next_after_seq.as_deref(), Some("4"));

    // Non-members are rejected; server-side app reads bypass membership.
    assert!(
        service
            .list_messages_sync(&outsider, &group.conversation_id, 30, None, None)
            .is_err()
    );
    assert!(
        service
            .list_messages_for_app_sync(&app, &group.conversation_id, 30, None, None)
            .is_ok()
    );

    // Server API may send as system or as an active app user without
    // membership; client send still requires joined membership.
    let system_message = service
        .send_message_as_app_sync(
            &app,
            &group.conversation_id,
            "system",
            None,
            &SendMessageRequest {
                message_type: "system".to_owned(),
                payload: Some(json!({"text": "system notice"})),
                ..Default::default()
            },
        )
        .expect("server system send");
    assert_eq!(system_message.sender_kind, "system");
    assert_eq!(system_message.sender_user_id, "");
    let app_user_message = service
        .send_message_as_app_sync(
            &app,
            &group.conversation_id,
            "user",
            Some("outsider"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "from server"})),
                ..Default::default()
            },
        )
        .expect("server user send");
    assert_eq!(app_user_message.sender_kind, "user");
    assert_eq!(app_user_message.sender_user_id, "outsider");
    assert!(
        service
            .send_message_sync(
                &app,
                &group.conversation_id,
                "user",
                Some("outsider"),
                &SendMessageRequest {
                    message_type: "text".to_owned(),
                    payload: Some(json!({"text": "not allowed"})),
                    ..Default::default()
                },
            )
            .is_err()
    );

    // Owner/admin recall works without the sender window; repeated recall is
    // idempotent; members recall their own messages in the window.
    let member_message = service
        .send_message_sync(
            &app,
            &group.conversation_id,
            "user",
            Some("member"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "member message"})),
                ..Default::default()
            },
        )
        .expect("member send");
    let recalled_by_owner = service
        .recall_message_sync(&owner, &group.conversation_id, &member_message.message_id)
        .expect("owner recalls member message");
    assert_eq!(recalled_by_owner.status, "recalled");
    assert_eq!(recalled_by_owner.payload, json!({}));
    let recalled_again = service
        .recall_message_sync(&owner, &group.conversation_id, &member_message.message_id)
        .expect("repeat recall is idempotent");
    assert_eq!(recalled_again.status, "recalled");
    assert_eq!(recalled_again.payload, json!({}));
    let owner_events = service
        .list_sync_events_sync(&owner, 0, 500)
        .expect("owner sync events after recall");
    assert_eq!(
        owner_events
            .items
            .iter()
            .filter(|event| {
                event.event_type == "message.recalled"
                    && event.message_id.as_deref() == Some(member_message.message_id.as_str())
            })
            .count(),
        1,
        "idempotent recall must not emit duplicate sync events"
    );
    assert!(
        service
            .recall_message_sync(&outsider, &group.conversation_id, &member_message.message_id)
            .is_err()
    );

    let editable = service
        .send_message_sync(
            &app,
            &group.conversation_id,
            "user",
            Some("member"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "editable"})),
                ..Default::default()
            },
        )
        .expect("member send editable");
    let edited = service
        .edit_message_sync(
            &member,
            &group.conversation_id,
            &editable.message_id,
            &im_cloud_service::EditMessageRequest {
                message_type: Some("text".to_owned()),
                payload: Some(json!({"text": "edited"})),
            },
        )
        .expect("member edits own message");
    assert_eq!(edited.status, "edited");
    assert_eq!(edited.payload, json!({"text": "edited"}));
    assert!(
        service
            .edit_message_sync(
                &owner,
                &group.conversation_id,
                &editable.message_id,
                &im_cloud_service::EditMessageRequest {
                    message_type: Some("text".to_owned()),
                    payload: Some(json!({"text": "hijacked"})),
                },
            )
            .is_err()
    );
    assert!(
        service
            .edit_message_sync(
                &member,
                &group.conversation_id,
                &editable.message_id,
                &im_cloud_service::EditMessageRequest {
                    message_type: Some("image".to_owned()),
                    payload: Some(json!({"text": "type change"})),
                },
            )
            .is_err()
    );
    assert!(
        service
            .edit_message_sync(
                &member,
                &group.conversation_id,
                &member_message.message_id,
                &im_cloud_service::EditMessageRequest {
                    message_type: None,
                    payload: Some(json!({"text": "edit recalled"})),
                },
            )
            .is_err()
    );
    let own_recalled = service
        .recall_message_sync(&member, &group.conversation_id, &editable.message_id)
        .expect("member recalls own message");
    assert_eq!(own_recalled.status, "recalled");
    assert_eq!(own_recalled.payload, json!({}));
}

#[test]
fn cursor_pagination_for_applications_members_inbox_and_sync_events() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    for key in ["alpha", "beta", "gamma"] {
        create_app(&service, &admin, key);
    }
    let app_page_one = service
        .list_applications_sync(&admin, 2, None)
        .expect("application page one");
    assert_eq!(app_page_one.items.len(), 2);
    assert!(app_page_one.page_info.has_more);
    let app_cursor = app_page_one
        .page_info
        .next_cursor
        .clone()
        .expect("application cursor is encoded");
    let app_page_two = service
        .list_applications_sync(&admin, 2, Some(&app_cursor))
        .expect("application page two");
    assert_eq!(app_page_two.items.len(), 1);
    assert!(!app_page_two.page_info.has_more);
    let mut application_ids: Vec<String> = app_page_one
        .items
        .iter()
        .chain(app_page_two.items.iter())
        .map(|application| application.application_id.clone())
        .collect();
    application_ids.sort();
    application_ids.dedup();
    assert_eq!(application_ids.len(), 3);
    let environment_names: Vec<&str> = app_page_one.items[0]
        .environments
        .iter()
        .map(|environment| environment.environment.as_str())
        .collect();
    assert_eq!(
        environment_names,
        vec!["development", "test", "production"]
    );

    let app = AppScope::new(
        &tenant,
        "0",
        &app_page_one.items[0].application_id,
        "development",
    );
    for user in ["alice", "bob", "carol"] {
        create_user(&service, &app, user);
    }
    let alice = user_scope(&app, "alice");
    let bob = user_scope(&app, "bob");
    let carol = user_scope(&app, "carol");
    let direct = service
        .create_direct_conversation_sync(&alice, "bob")
        .expect("direct conversation");
    let group = service
        .create_group_conversation_sync(
            &alice,
            &CreateGroupConversationRequest {
                name: "Inbox".to_owned(),
                member_user_ids: vec!["carol".to_owned()],
                ..Default::default()
            },
            false,
        )
        .expect("group conversation");
    service
        .send_message_sync(
            &app,
            &direct.conversation_id,
            "user",
            Some("alice"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "hi bob"})),
                ..Default::default()
            },
        )
        .expect("send direct");
    service
        .send_message_sync(
            &app,
            &group.conversation_id,
            "user",
            Some("alice"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "hi group"})),
                ..Default::default()
            },
        )
        .expect("send group");

    let inbox_page_one = service
        .list_conversations_sync(&alice, 1, None)
        .expect("inbox page one");
    assert_eq!(inbox_page_one.items.len(), 1);
    assert!(inbox_page_one.page_info.has_more);
    let inbox_cursor = inbox_page_one
        .page_info
        .next_cursor
        .clone()
        .expect("inbox cursor");
    let inbox_page_two = service
        .list_conversations_sync(&alice, 1, Some(&inbox_cursor))
        .expect("inbox page two");
    assert_eq!(inbox_page_two.items.len(), 1);
    assert!(!inbox_page_two.page_info.has_more);
    assert_ne!(
        inbox_page_one.items[0].conversation_id,
        inbox_page_two.items[0].conversation_id
    );

    // Member cursor uses the same encoded IdCursor format as the next request.
    let members_page_one = service
        .list_members_sync(&alice, &group.conversation_id, 1, None)
        .expect("members page one");
    assert_eq!(members_page_one.items.len(), 1);
    assert!(members_page_one.page_info.has_more);
    let members_cursor = members_page_one
        .page_info
        .next_cursor
        .clone()
        .expect("members cursor is encoded");
    let members_page_two = service
        .list_members_sync(
            &alice,
            &group.conversation_id,
            1,
            Some(&members_cursor),
        )
        .expect("members page two");
    assert_eq!(members_page_two.items.len(), 1);
    assert_ne!(
        members_page_one.items[0].user_id,
        members_page_two.items[0].user_id
    );

    // Sync event pages advance by event_seq and never repeat the boundary.
    let events_page_one = service
        .list_sync_events_sync(&carol, 0, 1)
        .expect("sync events page one");
    assert!(!events_page_one.items.is_empty());
    let first_seq: i64 = events_page_one.items[0]
        .event_seq
        .parse()
        .expect("event seq");
    assert_eq!(
        events_page_one.page_info.next_cursor.as_deref(),
        Some(events_page_one.items[0].event_seq.as_str())
    );
    let events_page_two = service
        .list_sync_events_sync(&carol, first_seq, 10)
        .expect("sync events page two");
    assert!(
        events_page_two
            .items
            .iter()
            .all(|event| event.event_seq.parse::<i64>().expect("event seq") > first_seq)
    );
    // Use bob's inbox too so the fixture exercises a peer view as well.
    let bob_inbox = service
        .list_conversations_sync(&bob, 30, None)
        .expect("bob inbox");
    assert_eq!(bob_inbox.items.len(), 1);
    assert_eq!(
        bob_inbox.items[0].peer_user_id.as_deref(),
        Some("alice")
    );
}

#[test]
fn application_updates_environments_and_disabled_enforcement() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "lifecycle");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify server key"),
    );
    create_user(&service, &app, "u1");
    let token = issue_token(&service, &app, "u1");

    // Environment listing exposes the three ordered environments.
    let environments = service
        .list_environments_sync(&admin, &app_record.application_id)
        .expect("list environments");
    let names: Vec<&str> = environments
        .iter()
        .map(|environment| environment.environment.as_str())
        .collect();
    assert_eq!(names, vec!["development", "test", "production"]);

    // Update application metadata; omitted settings/fields keep prior values.
    let updated = service
        .update_application_sync(
            &admin,
            &app_record.application_id,
            &UpdateApplicationRequest {
                name: Some("Lifecycle Renamed".to_owned()),
                description: Some("updated description".to_owned()),
                app_type: Some("chat".to_owned()),
                settings: Some(json!({"maxMembers": 200})),
                ..Default::default()
            },
            "tester",
        )
        .expect("update application");
    assert_eq!(updated.name, "Lifecycle Renamed");
    assert_eq!(updated.description, "updated description");
    assert_eq!(updated.app_type, "chat");
    let renamed_only = service
        .update_application_sync(
            &admin,
            &app_record.application_id,
            &UpdateApplicationRequest {
                name: Some("Lifecycle Renamed Only".to_owned()),
                ..Default::default()
            },
            "tester",
        )
        .expect("update name only");
    assert_eq!(renamed_only.name, "Lifecycle Renamed Only");
    assert_eq!(renamed_only.description, "updated description");
    assert!(
        service
            .update_application_sync(
                &admin,
                &app_record.application_id,
                &UpdateApplicationRequest {
                    status: Some("deleted".to_owned()),
                    ..Default::default()
                },
                "tester",
            )
            .is_err()
    );
    assert!(
        service
            .create_credential_sync(
                &admin,
                &app_record.application_id,
                "test",
                &CreateCredentialRequest {
                    kind: "invalid".to_owned(),
                    ..Default::default()
                },
                "tester",
            )
            .is_err()
    );
    let client_credential = service
        .create_credential_sync(
            &admin,
            &app_record.application_id,
            "test",
            &CreateCredentialRequest {
                kind: "client".to_owned(),
                ..Default::default()
            },
            "tester",
        )
        .expect("client credential");
    assert_eq!(client_credential.credential.scopes, vec!["im.client"]);
    assert!(service.verify_server_key_sync(&client_credential.secret).is_err());
    let listed_credentials = service
        .list_credentials_sync(&admin, &app_record.application_id, "test")
        .expect("list credentials");
    assert!(
        listed_credentials
            .iter()
            .any(|credential| credential.credential_id
                == client_credential.credential.credential_id
                && credential.scopes == vec!["im.client"])
    );

    // Disabling the application stops credentials and issued tokens; enabling
    // restores them without leaking into another tenant.
    let disabled = service
        .update_application_sync(
            &admin,
            &app_record.application_id,
            &UpdateApplicationRequest {
                status: Some("disabled".to_owned()),
                ..Default::default()
            },
            "tester",
        )
        .expect("disable application");
    assert_eq!(disabled.status, "disabled");
    assert!(disabled.disabled_at.is_some());
    assert!(service.verify_server_key_sync(&credential.secret).is_err());
    assert!(service.verify_user_token_sync(&token.token).is_err());
    assert!(
        service
            .issue_user_token_sync(&app, "u1", &IssueTokenRequest::default())
            .is_err(),
        "disabled applications must not issue new user tokens"
    );
    assert!(
        service
            .create_credential_sync(
                &admin,
                &app_record.application_id,
                "test",
                &CreateCredentialRequest {
                    kind: "server".to_owned(),
                    ..Default::default()
                },
                "tester",
            )
            .is_err()
    );
    let other_admin = admin_for(&new_tenant());
    assert!(
        service
            .list_environments_sync(&other_admin, &app_record.application_id)
            .is_err()
    );
    let active = service
        .update_application_sync(
            &admin,
            &app_record.application_id,
            &UpdateApplicationRequest {
                status: Some("active".to_owned()),
                ..Default::default()
            },
            "tester",
        )
        .expect("re-enable application");
    assert_eq!(active.status, "active");
    assert!(active.disabled_at.is_none());
    assert!(service.verify_server_key_sync(&credential.secret).is_ok());
    assert!(service.verify_user_token_sync(&token.token).is_ok());
}

#[test]
fn validation_devices_usage_and_mark_read_bounds() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "validation");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "production");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify"),
    );
    for user in ["alice", "bob", "outsider"] {
        create_user(&service, &app, user);
    }
    let alice = user_scope(&app, "alice");
    let bob = user_scope(&app, "bob");
    let outsider = user_scope(&app, "outsider");
    let direct = service
        .create_direct_conversation_sync(&alice, "bob")
        .expect("direct conversation");

    // User list status filtering and cursor pagination.
    service
        .update_user_sync(
            &app,
            "bob",
            &UpdateUserRequest {
                status: Some("disabled".to_owned()),
                ..Default::default()
            },
        )
        .expect("disable bob");
    let bob_events = service
        .list_sync_events_sync(&bob, 0, 50)
        .expect("bob sync events");
    assert!(
        bob_events
            .items
            .iter()
            .any(|event| event.event_type == "user.updated"
                && event.payload["userId"] == json!("bob")),
        "profile update must append a user.updated sync event"
    );
    let disabled_users = service
        .list_users_sync(&app, 10, None, Some("disabled"))
        .expect("disabled users");
    assert_eq!(disabled_users.items.len(), 1);
    assert_eq!(disabled_users.items[0].user_id, "bob");
    let active_users = service
        .list_users_sync(&app, 10, None, Some("active"))
        .expect("active users");
    assert!(
        active_users
            .items
            .iter()
            .all(|user| user.user_id != "bob")
    );
    assert!(
        service
            .list_users_sync(&app, 0, None, None)
            .is_ok(),
        "limit 0 uses the default page size"
    );
    assert!(service.list_users_sync(&app, -1, None, None).is_err());

    // Device listing and revocation state, plus token input validation.
    let device_one = issue_token_with_device(&service, &app, "alice", "device-1");
    let device_two = issue_token_with_device(&service, &app, "alice", "device-2");
    assert!(service.issue_user_token_sync(&app, "ghost", &IssueTokenRequest::default()).is_err());
    assert!(
        service
            .issue_user_token_sync(
                &app,
                "alice",
                &IssueTokenRequest {
                    device_name: Some("x".repeat(129)),
                    ..Default::default()
                },
            )
            .is_err()
    );
    assert!(
        service
            .issue_user_token_sync(
                &app,
                "alice",
                &IssueTokenRequest {
                    device_name: Some("bad\nname".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );
    assert!(
        service
            .issue_user_token_sync(
                &app,
                "alice",
                &IssueTokenRequest {
                    device_id: Some("bad device id".to_owned()),
                    ..Default::default()
                },
            )
            .is_err()
    );
    let devices = service.list_devices_sync(&alice).expect("devices");
    assert_eq!(devices.len(), 2);
    assert!(devices.iter().any(|device| device.device_id == device_one.device_id));
    assert!(devices.iter().any(|device| device.device_id == device_two.device_id));
    service
        .revoke_device_sync(&alice, &device_two.device_id)
        .expect("revoke device two");
    let devices = service.list_devices_sync(&alice).expect("devices after revoke");
    let revoked = devices
        .iter()
        .find(|device| device.device_id == device_two.device_id)
        .expect("revoked device listed");
    assert_eq!(revoked.status, "revoked");
    assert!(revoked.revoked_at.is_some());
    assert!(service.verify_user_token_sync(&device_two.token).is_err());
    assert!(service.verify_user_token_sync(&device_one.token).is_ok());
    assert!(service.revoke_session_sync(&alice, "missing-session").is_err());

    // Preferences support partial updates that preserve unspecified flags.
    let pinned = service
        .set_conversation_preferences_sync(
            &alice,
            &direct.conversation_id,
            &im_cloud_service::ConversationPreferencesRequest {
                pinned: Some(true),
                muted: Some(true),
                hidden: None,
            },
        )
        .expect("pin and mute");
    assert!(pinned.pinned && pinned.muted && !pinned.hidden);
    let hidden = service
        .set_conversation_preferences_sync(
            &alice,
            &direct.conversation_id,
            &im_cloud_service::ConversationPreferencesRequest {
                hidden: Some(true),
                ..Default::default()
            },
        )
        .expect("hide while preserving flags");
    assert!(hidden.pinned && hidden.muted && hidden.hidden);
    let preference_events = service
        .list_sync_events_sync(&alice, 0, 200)
        .expect("preference sync events");
    assert!(preference_events.items.iter().any(|event| {
        event.event_type == "conversation.preferences_updated"
            && event.conversation_id.as_deref() == Some(direct.conversation_id.as_str())
            && event.payload["pinned"] == json!(true)
            && event.payload["muted"] == json!(true)
            && event.payload["hidden"] == json!(true)
    }));
    assert!(
        service
            .set_conversation_preferences_sync(
                &outsider,
                &direct.conversation_id,
                &im_cloud_service::ConversationPreferencesRequest {
                    pinned: Some(true),
                    ..Default::default()
                },
            )
            .is_err()
    );
    service
        .set_conversation_preferences_sync(
            &alice,
            &direct.conversation_id,
            &im_cloud_service::ConversationPreferencesRequest {
                hidden: Some(false),
                ..Default::default()
            },
        )
        .expect("unhide");

    // Message validation boundaries.
    let invalid_messages = [
        SendMessageRequest {
            message_type: "Bad Type".to_owned(),
            ..Default::default()
        },
        SendMessageRequest {
            message_type: "text".to_owned(),
            payload: Some(json!(["not", "an", "object"])),
            ..Default::default()
        },
        SendMessageRequest {
            message_type: "text".to_owned(),
            payload: Some(json!({"text": "x".repeat(300 * 1024)})),
            ..Default::default()
        },
        SendMessageRequest {
            message_type: "text".to_owned(),
            client_msg_id: Some("x".repeat(129)),
            ..Default::default()
        },
        SendMessageRequest {
            message_type: "text".to_owned(),
            client_msg_id: Some("bad\u{0001}id".to_owned()),
            ..Default::default()
        },
        SendMessageRequest {
            message_type: "text".to_owned(),
            reply_to_message_id: Some("bad reply id".to_owned()),
            ..Default::default()
        },
    ];
    for request in invalid_messages {
        assert!(
            service
                .send_message_sync(&app, &direct.conversation_id, "user", Some("alice"), &request)
                .is_err()
        );
    }

    // Send two valid messages and verify read-cursor clamping/no-regression.
    let first = service
        .send_message_sync(
            &app,
            &direct.conversation_id,
            "user",
            Some("alice"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "one"})),
                ..Default::default()
            },
        )
        .expect("first message");
    let second = service
        .send_message_sync(
            &app,
            &direct.conversation_id,
            "user",
            Some("alice"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "two"})),
                ..Default::default()
            },
        )
        .expect("second message");
    assert_eq!(first.message_seq, "1");
    assert_eq!(second.message_seq, "2");
    let clamped = service
        .mark_read_sync(
            &bob,
            &direct.conversation_id,
            &MarkReadRequest {
                read_seq: "999".to_owned(),
            },
        )
        .expect("mark read clamps to latest sequence");
    assert_eq!(clamped.read_seq, "2");
    let stale = service
        .mark_read_sync(
            &bob,
            &direct.conversation_id,
            &MarkReadRequest {
                read_seq: "1".to_owned(),
            },
        )
        .expect("older mark read does not regress");
    assert_eq!(stale.read_seq, "2");
    assert!(
        service
            .mark_read_sync(
                &outsider,
                &direct.conversation_id,
                &MarkReadRequest {
                    read_seq: "1".to_owned(),
                },
            )
            .is_err()
    );
    assert!(
        service
            .mark_read_sync(
                &bob,
                &direct.conversation_id,
                &MarkReadRequest {
                    read_seq: "-1".to_owned(),
                },
            )
            .is_err()
    );

    // Server-side conversation lookup bypasses membership; unknown id fails.
    let server_view = service
        .get_conversation_for_app_sync(&app, &direct.conversation_id)
        .expect("server conversation view");
    assert_eq!(server_view.conversation_id, direct.conversation_id);
    assert_eq!(server_view.peer_user_id, None);
    assert!(service.get_conversation_for_app_sync(&app, "missing-conversation").is_err());

    // Usage summary returns the current month by default and validates period.
    let usage = service
        .usage_summary_sync(&app, None)
        .expect("default usage period");
    assert_eq!(
        usage
            .metrics
            .iter()
            .find(|metric| metric.metric == "message_accepted")
            .map(|metric| metric.quantity.as_str()),
        Some("2")
    );
    assert!(service.usage_summary_sync(&app, Some("2026-13")).is_err());
    assert!(service.usage_summary_sync(&app, Some("bad")).is_err());
}

#[test]
fn concurrent_direct_open_send_and_rotation_are_serialized() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "concurrency");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify"),
    );
    create_user(&service, &app, "alice");
    create_user(&service, &app, "bob");
    let alice = user_scope(&app, "alice");

    // Concurrent direct-conversation opens for the same pair must converge on
    // one conversation instead of racing the unique direct_key index.
    let open_handles: Vec<_> = (0..4)
        .map(|_| {
            let service = service.clone();
            let scope = alice.clone();
            std::thread::spawn(move || {
                service
                    .create_direct_conversation_sync(&scope, "bob")
                    .expect("concurrent direct open")
                    .conversation_id
            })
        })
        .collect();
    let conversation_ids: std::collections::HashSet<String> = open_handles
        .into_iter()
        .map(|handle| handle.join().expect("direct open join"))
        .collect();
    assert_eq!(
        conversation_ids.len(),
        1,
        "concurrent direct opens must share one conversation"
    );
    let conversation_id = conversation_ids.into_iter().next().expect("conversation id");

    // Concurrent retries with the same clientMsgId must serialize behind the
    // conversation row lock: one message, one sequence, one usage unit.
    let send_handles: Vec<_> = (0..4)
        .map(|_| {
            let service = service.clone();
            let scope = alice.clone();
            let conversation_id = conversation_id.clone();
            std::thread::spawn(move || {
                service
                    .send_message_sync(
                        &scope.app,
                        &conversation_id,
                        "user",
                        Some(&scope.user_id),
                        &SendMessageRequest {
                            message_type: "text".to_owned(),
                            payload: Some(json!({"text": "idempotent"})),
                            client_msg_id: Some("retry-1".to_owned()),
                            ..Default::default()
                        },
                    )
                    .expect("concurrent idempotent send")
            })
        })
        .collect();
    let messages: Vec<_> = send_handles
        .into_iter()
        .map(|handle| handle.join().expect("send join"))
        .collect();
    let message_ids: std::collections::HashSet<&str> =
        messages.iter().map(|message| message.message_id.as_str()).collect();
    let sequences: std::collections::HashSet<&str> =
        messages.iter().map(|message| message.message_seq.as_str()).collect();
    assert_eq!(message_ids.len(), 1, "one message id for all retries");
    assert_eq!(sequences.len(), 1, "one sequence for all retries");
    let history = service
        .list_messages_for_app_sync(&app, &conversation_id, 50, None, None)
        .expect("message history");
    assert_eq!(history.items.len(), 1, "retries must not create extra messages");
    let usage = service
        .usage_summary_sync(&app, None)
        .expect("usage summary");
    assert_eq!(
        usage
            .metrics
            .iter()
            .find(|metric| metric.metric == "message_accepted")
            .map(|metric| metric.quantity.as_str()),
        Some("1"),
        "idempotent retries must meter one accepted message"
    );

    // Concurrent rotations of one active credential: the row lock lets exactly
    // one transaction create the replacement and revoke the old secret.
    let rotate_handles: Vec<_> = (0..4)
        .map(|_| {
            let service = service.clone();
            let admin = admin.clone();
            let application_id = app_record.application_id.clone();
            let credential_id = credential.credential.credential_id.clone();
            std::thread::spawn(move || {
                service.rotate_credential_sync(
                    &admin,
                    &application_id,
                    "test",
                    &credential_id,
                    "tester",
                )
            })
        })
        .collect();
    let rotations: Vec<_> = rotate_handles
        .into_iter()
        .map(|handle| handle.join().expect("rotation join"))
        .collect();
    let successes: Vec<_> = rotations
        .iter()
        .filter_map(|result| result.as_ref().ok())
        .collect();
    assert_eq!(successes.len(), 1, "exactly one concurrent rotation may succeed");
    let listed = service
        .list_credentials_sync(&admin, &app_record.application_id, "test")
        .expect("credential list");
    let active: Vec<_> = listed.iter().filter(|item| item.status == "active").collect();
    assert_eq!(active.len(), 1, "rotation must leave exactly one active credential");
    assert!(
        service.verify_server_key_sync(&credential.secret).is_err(),
        "old key must be revoked by the winning rotation"
    );
    assert!(
        service.verify_server_key_sync(&successes[0].secret).is_ok(),
        "winning replacement key must authenticate"
    );
}

#[test]
fn message_reply_summary_and_recall_authorization_are_consistent() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "summaries");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify"),
    );
    create_user(&service, &app, "alice");
    create_user(&service, &app, "bob");
    let alice = user_scope(&app, "alice");
    let bob = user_scope(&app, "bob");
    let direct = service
        .create_direct_conversation_sync(&alice, "bob")
        .expect("direct conversation");

    let first = service
        .send_message_sync(
            &app,
            &direct.conversation_id,
            "user",
            Some("alice"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "original text"})),
                ..Default::default()
            },
        )
        .expect("first message");
    let inbox = service.list_conversations_sync(&bob, 30, None).expect("inbox");
    assert_eq!(
        inbox.items[0].last_message_summary.as_deref(),
        Some("original text")
    );

    // A reply must resolve to a message in the same scoped conversation.
    assert!(
        service
            .send_message_sync(
                &app,
                &direct.conversation_id,
                "user",
                Some("bob"),
                &SendMessageRequest {
                    message_type: "text".to_owned(),
                    payload: Some(json!({"text": "dangling reply"})),
                    reply_to_message_id: Some("imm_missing_message".to_owned()),
                    ..Default::default()
                },
            )
            .is_err(),
        "replyToMessageId must reference an existing message in the conversation"
    );
    let reply = service
        .send_message_sync(
            &app,
            &direct.conversation_id,
            "user",
            Some("bob"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "reply text"})),
                reply_to_message_id: Some(first.message_id.clone()),
                ..Default::default()
            },
        )
        .expect("valid reply");
    assert_eq!(reply.reply_to_message_id.as_deref(), Some(first.message_id.as_str()));

    // Editing the latest message refreshes the inbox preview.
    service
        .edit_message_sync(
            &bob,
            &direct.conversation_id,
            &reply.message_id,
            &im_cloud_service::EditMessageRequest {
                message_type: Some("text".to_owned()),
                payload: Some(json!({"text": "edited reply"})),
            },
        )
        .expect("edit reply");
    let inbox = service.list_conversations_sync(&alice, 30, None).expect("inbox");
    assert_eq!(
        inbox.items[0].last_message_summary.as_deref(),
        Some("edited reply")
    );

    // Recalling the latest message clears the inbox preview payload.
    service
        .recall_message_sync(&bob, &direct.conversation_id, &reply.message_id)
        .expect("recall latest");
    let inbox = service.list_conversations_sync(&alice, 30, None).expect("inbox");
    assert_eq!(inbox.items[0].last_message_summary, None);

    // A non-sender member must not receive a success response for an already
    // recalled message.
    assert!(
        service
            .recall_message_sync(&alice, &direct.conversation_id, &reply.message_id)
            .is_err(),
        "unrelated members cannot recall an already recalled message"
    );

    // Recalling an older message keeps the newer inbox preview intact.
    let later = service
        .send_message_sync(
            &app,
            &direct.conversation_id,
            "user",
            Some("bob"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "newest text"})),
                ..Default::default()
            },
        )
        .expect("newest message");
    service
        .recall_message_sync(&alice, &direct.conversation_id, &first.message_id)
        .expect("recall older message");
    let inbox = service.list_conversations_sync(&alice, 30, None).expect("inbox");
    assert_eq!(
        inbox.items[0].last_message_summary.as_deref(),
        Some("newest text")
    );
    assert_eq!(
        inbox.items[0].last_message_id.as_deref(),
        Some(later.message_id.as_str())
    );
}

#[test]
fn user_management_events_write_scoped_audit_records() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app_record = create_app(&service, &admin, "audited");
    let credential = create_server_key(&service, &admin, &app_record.application_id, "test");
    let app = app_scope_from_credential(
        &service
            .verify_server_key_sync(&credential.secret)
            .expect("verify"),
    );

    service
        .create_user_with_actor_sync(
            &app,
            &CreateUserRequest {
                user_id: "audited-user".to_owned(),
                ..Default::default()
            },
            "api-key",
            "imcred_actor_create",
        )
        .expect("audited create");
    service
        .update_user_with_actor_sync(
            &app,
            "audited-user",
            &UpdateUserRequest {
                nickname: Some("Audited".to_owned()),
                ..Default::default()
            },
            "iam-user",
            "console-actor",
        )
        .expect("audited update");
    let token = service
        .issue_user_token_with_actor_sync(
            &app,
            "audited-user",
            &IssueTokenRequest {
                device_id: Some("audited-device".to_owned()),
                ..Default::default()
            },
            "api-key",
            "imcred_actor_token",
        )
        .expect("audited token");
    let user = user_scope(&app, "audited-user");
    service
        .revoke_session_with_actor_sync(
            &user,
            &token.session_id,
            "user",
            "audited-user",
        )
        .expect("audited session revoke");
    service
        .revoke_device_with_actor_sync(&user, "audited-device", "user", "audited-user")
        .expect("audited device revoke");

    let mut client = postgres::Client::connect(&database_url(), postgres::NoTls)
        .expect("audit query database connection");
    let rows = client
        .query(
            "SELECT action, actor_kind, actor_id, target_type, target_id              FROM im_cloud_audit_records              WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3                AND environment = $4                AND (target_id = $5 OR target_id = $6 OR target_id = $7)              ORDER BY action ASC",
            &[
                &tenant,
                &"0",
                &app_record.application_id,
                &"test",
                &"audited-user",
                &token.session_id,
                &"audited-device",
            ],
        )
        .expect("audit rows");
    let find = |action: &str| {
        rows.iter()
            .find(|row| row.get::<_, String>("action") == action)
            .unwrap_or_else(|| panic!("missing audit action {action}"))
    };
    let created = find("user.created");
    assert_eq!(created.get::<_, String>("actor_kind"), "api-key");
    assert_eq!(created.get::<_, String>("actor_id"), "imcred_actor_create");
    assert_eq!(created.get::<_, String>("target_type"), "user");
    assert_eq!(created.get::<_, String>("target_id"), "audited-user");
    let updated = find("user.updated");
    assert_eq!(updated.get::<_, String>("actor_kind"), "iam-user");
    assert_eq!(updated.get::<_, String>("actor_id"), "console-actor");
    let issued = find("user.token_issued");
    assert_eq!(issued.get::<_, String>("actor_id"), "imcred_actor_token");
    let device_revoked = find("device.revoked");
    assert_eq!(device_revoked.get::<_, String>("target_type"), "device");
    assert_eq!(device_revoked.get::<_, String>("target_id"), "audited-device");
    let session_revoked = find("session.revoked");
    assert_eq!(session_revoked.get::<_, String>("target_type"), "session");
    assert_eq!(session_revoked.get::<_, String>("target_id"), token.session_id);
}

#[test]
fn cloud_game_rooms_are_tenant_application_scoped_and_enforce_capacity() {
    let service = service();
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app = create_app(&service, &admin, "game");
    let credential = create_server_key(&service, &admin, &app.application_id, "development");
    let verified = service
        .verify_server_key_sync(&credential.secret)
        .expect("verify server key");
    let scope = app_scope_from_credential(&verified);
    for user_id in ["owner", "player", "late"] {
        create_user(&service, &scope, user_id);
    }

    let room = service
        .create_game_room_sync(
            &scope,
            &im_cloud_service::CreateGameRoomRequest {
                game_id: "chess".to_owned(),
                name: "Lobby 1".to_owned(),
                owner_user_id: "owner".to_owned(),
                member_user_ids: vec!["player".to_owned()],
                max_members: Some(2),
                metadata: Some(json!({"region": "eu-west", "ranked": true})),
            },
            "api-key",
        )
        .expect("create game room");
    assert_eq!(room.game_id, "chess");
    assert_eq!(room.member_count, 2);
    assert_eq!(room.max_members, 2);
    assert_eq!(room.metadata["region"], "eu-west");
    assert_eq!(room.status, "active");

    let page = service
        .list_game_rooms_sync(&scope, 20, None, Some("active"))
        .expect("list game rooms");
    assert!(page.items.iter().any(|item| item.room_id == room.room_id));

    let player = user_scope(&scope, "player");
    let late = user_scope(&scope, "late");
    let full = service.join_game_room_sync(&late, &room.room_id);
    assert!(full.is_err(), "full room must reject a new player");

    let updated = service
        .update_game_room_sync(
            &scope,
            &room.room_id,
            &im_cloud_service::UpdateGameRoomRequest {
                name: Some("Lobby 1 ranked".to_owned()),
                max_members: Some(3),
                metadata: Some(json!({"region": "eu-west", "ranked": false})),
            },
            "api-key",
        )
        .expect("update game room");
    assert_eq!(updated.name, "Lobby 1 ranked");
    assert_eq!(updated.max_members, 3);
    assert_eq!(updated.metadata["ranked"], false);

    let joined = service
        .join_game_room_sync(&late, &room.room_id)
        .expect("join with capacity");
    assert_eq!(joined.member_count, 3);
    let repeated = service
        .join_game_room_sync(&late, &room.room_id)
        .expect("idempotent join");
    assert_eq!(repeated.member_count, 3);
    let left = service
        .leave_game_room_sync(&player, &room.room_id)
        .expect("leave game room");
    assert_eq!(left.member_count, 2);

    let other_app = create_app(&service, &admin, "other-game");
    let other_credential = create_server_key(&service, &admin, &other_app.application_id, "development");
    let other_verified = service
        .verify_server_key_sync(&other_credential.secret)
        .expect("verify other server key");
    let other_scope = app_scope_from_credential(&other_verified);
    let hidden = service.get_game_room_sync(&other_scope, &room.room_id);
    assert!(hidden.is_err(), "game room is scoped to its application");

    service
        .dissolve_game_room_sync(&scope, &room.room_id, "api-key")
        .expect("dissolve game room");
    let dissolved = service
        .get_game_room_sync(&scope, &room.room_id)
        .expect("dissolved room is still addressable");
    assert_eq!(dissolved.status, "dissolved");
    assert_eq!(dissolved.member_count, 0);
}

#[test]
fn cloud_messages_are_moderated_and_audit_records_emitted() {
    use im_domain_core::moderation::{
        KeywordModerationProvider, ModerationAction, ModerationAuditRecord, ModerationAuditSink,
    };
    use std::sync::{Arc, Mutex};

    struct RecordingSink {
        records: Mutex<Vec<ModerationAuditRecord>>,
    }

    impl ModerationAuditSink for RecordingSink {
        fn record(&self, record: &ModerationAuditRecord) -> Result<(), String> {
            self.records
                .lock()
                .map_err(|_| "sink lock poisoned".to_owned())?
                .push(record.clone());
            Ok(())
        }
    }

    let sink = Arc::new(RecordingSink {
        records: Mutex::new(Vec::new()),
    });
    let service = service()
        .with_message_moderation(Arc::new(KeywordModerationProvider::new(vec![
            "blockedword".into(),
        ])))
        .with_moderation_audit_sink(sink.clone());
    let tenant = new_tenant();
    let admin = admin_for(&tenant);
    let app = create_app(&service, &admin, "game-moderation");
    let credential = create_server_key(&service, &admin, &app.application_id, "development");
    let verified = service
        .verify_server_key_sync(&credential.secret)
        .expect("verify server key");
    let scope = app_scope_from_credential(&verified);
    for user_id in ["owner", "player"] {
        create_user(&service, &scope, user_id);
    }
    let room = service
        .create_game_room_sync(
            &scope,
            &im_cloud_service::CreateGameRoomRequest {
                game_id: "chess".to_owned(),
                name: "Moderated Lobby".to_owned(),
                owner_user_id: "owner".to_owned(),
                member_user_ids: vec!["player".to_owned()],
                max_members: Some(8),
                metadata: Some(json!({})),
            },
            "api-key",
        )
        .expect("create game room");
    let blocked = service.send_message_sync(
        &scope,
        &room.room_id,
        "user",
        Some("owner"),
        &SendMessageRequest {
            message_type: "text".to_owned(),
            payload: Some(json!({"text": "please say blockedword"})),
            client_msg_id: Some("cloud-mod-1".to_owned()),
            ..Default::default()
        },
    );
    assert!(blocked.is_err(), "blocked cloud message must be rejected");
    let clean = service
        .send_message_sync(
            &scope,
            &room.room_id,
            "user",
            Some("owner"),
            &SendMessageRequest {
                message_type: "text".to_owned(),
                payload: Some(json!({"text": "gg wp"})),
                client_msg_id: Some("cloud-mod-2".to_owned()),
                ..Default::default()
            },
        )
        .expect("clean cloud message posts");
    assert!(clean.message_id.starts_with("immsg_"));
    let records = sink.records.lock().expect("records lock");
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].action, ModerationAction::Block);
    assert_eq!(records[0].conversation_id, room.room_id);
    assert_eq!(records[0].sender_id, "owner");
    assert_eq!(records[1].action, ModerationAction::Allow);
    assert!(!records[0].content_sha256.is_empty());
    assert_eq!(records[1].provider, "im.keyword_moderation.v1");
}
