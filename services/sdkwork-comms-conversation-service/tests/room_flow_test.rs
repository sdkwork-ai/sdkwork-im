use conversation_runtime::{
    ConversationRuntime, CreateRoomCommand, EnterRoomCommand, InMemoryJournal, PostMessageCommand,
};
use im_domain_core::message::{ContentPart, MessageBody, MessageType, Sender};

#[test]
fn test_game_room_create_enter_and_post_message() {
    let runtime = ConversationRuntime::new(InMemoryJournal::default());

    let created = runtime
        .create_room_with_creator_kind(
            CreateRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_a".into(),
                conversation_id: String::new(),
                room_id: "room_game_flow".into(),
                room_kind: "game".into(),
                creator_id: "1".into(),
                max_members: None,
            },
            "user",
        )
        .expect("game room create should succeed");
    assert!(created.conversation_id.starts_with("r_"));

    runtime
        .enter_room_with_principal_kind(
            EnterRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_a".into(),
                room_id: "room_game_flow".into(),
                principal_id: "1040".into(),
                principal_kind: "user".into(),
            },
            "user",
        )
        .expect("player should enter game room");

    let posted = runtime
        .post_message(PostMessageCommand {
            tenant_id: "100001".into(),
            organization_id: "org_a".into(),
            conversation_id: created.conversation_id,
            sender: Sender {
                id: "1040".into(),
                kind: "user".into(),
                member_id: None,
                device_id: None,
                session_id: Some("s_player".into()),
                metadata: Default::default(),
            },
            client_msg_id: Some("move-1".into()),
            message_type: MessageType::Standard,
            body: MessageBody {
                summary: Some("play".into()),
                parts: vec![ContentPart::Data(im_domain_core::message::DataPart {
                    schema_ref: im_domain_core::room::game_move_schema_ref("landlord.play"),
                    encoding: "application/json".into(),
                    payload: r#"{"seat":1,"cards":["7S"]}"#.into(),
                })],
                render_hints: Default::default(),
                reply_to: None,
            },
        })
        .expect("game move message should post");

    assert_eq!(posted.message_seq, 1);
}

#[test]
fn test_live_room_message_rate_limit_rejects_burst_posts() {
    let runtime = ConversationRuntime::new(InMemoryJournal::default());
    let created = runtime
        .create_room_with_creator_kind(
            CreateRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_a".into(),
                conversation_id: String::new(),
                room_id: "room_live_rate".into(),
                room_kind: "live".into(),
                creator_id: "1".into(),
                max_members: None,
            },
            "user",
        )
        .expect("live room create should succeed");
    assert!(created.conversation_id.starts_with("r_"));
    let conversation_id = created.conversation_id;

    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("SDKWORK_IM_LIVE_ROOM_MESSAGE_RATE_LIMIT", "2");
    }

    let post = |client_msg_id: &str| {
        runtime.post_message(PostMessageCommand {
            tenant_id: "100001".into(),
            organization_id: "org_a".into(),
            conversation_id: conversation_id.clone(),
            sender: Sender {
                id: "1".into(),
                kind: "user".into(),
                member_id: None,
                device_id: None,
                session_id: Some("s_owner".into()),
                metadata: Default::default(),
            },
            client_msg_id: Some(client_msg_id.into()),
            message_type: MessageType::Standard,
            body: MessageBody {
                summary: Some("hi".into()),
                parts: vec![ContentPart::text("hi")],
                render_hints: Default::default(),
                reply_to: None,
            },
        })
    };

    post("live-1").expect("first live message should post");
    post("live-2").expect("second live message should post");
    let burst = post("live-3").expect_err("third live message should hit rate limit");
    assert!(
        format!("{burst:?}").contains("rate limit"),
        "expected rate limit error, got: {burst:?}"
    );

    // The workspace lints deny `unsafe_code`; this reviewed process-identity
    // env-bootstrap site opts back in locally (deny is allow-overrideable).
    #[allow(unsafe_code)]
    unsafe {
        std::env::remove_var("SDKWORK_IM_LIVE_ROOM_MESSAGE_RATE_LIMIT");
    }
}

#[test]
fn test_game_room_custom_capacity_is_enforced() {
    let runtime = ConversationRuntime::new(InMemoryJournal::default());
    let created = runtime
        .create_room_with_creator_kind(
            CreateRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_a".into(),
                conversation_id: String::new(),
                room_id: "room_game_squad_4".into(),
                room_kind: "game".into(),
                creator_id: "1".into(),
                max_members: Some(2),
            },
            "user",
        )
        .expect("game room with custom capacity should be created");
    let view = runtime
        .room_view("100001", "org_a", "room_game_squad_4")
        .expect("room view");
    assert_eq!(view.max_members, 2);

    runtime
        .enter_room_with_principal_kind(
            EnterRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_a".into(),
                room_id: "room_game_squad_4".into(),
                principal_id: "2".into(),
                principal_kind: "user".into(),
            },
            "user",
        )
        .expect("second player fits capacity");

    let rejected = runtime
        .enter_room_with_principal_kind(
            EnterRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_a".into(),
                room_id: "room_game_squad_4".into(),
                principal_id: "3".into(),
                principal_kind: "user".into(),
            },
            "user",
        )
        .expect_err("third player must be rejected at capacity 2");
    assert!(format!("{rejected:?}").contains("maximum active member count"));
    assert!(created.conversation_id.starts_with("r_"));

    let invalid = runtime
        .create_room_with_creator_kind(
            CreateRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_a".into(),
                conversation_id: String::new(),
                room_id: "room_game_invalid".into(),
                room_kind: "game".into(),
                creator_id: "1".into(),
                max_members: Some(9),
            },
            "user",
        )
        .expect_err("game room capacity above kind default must be rejected");
    assert!(format!("{invalid:?}").contains("maxMembers"));
}

#[test]
fn test_game_room_message_rate_limit_rejects_burst_posts() {
    let runtime = ConversationRuntime::new(InMemoryJournal::default());
    let created = runtime
        .create_room_with_creator_kind(
            CreateRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_rate".into(),
                conversation_id: String::new(),
                room_id: "room_game_rate".into(),
                room_kind: "game".into(),
                creator_id: "1".into(),
                max_members: None,
            },
            "user",
        )
        .expect("game room create should succeed");
    let conversation_id = created.conversation_id;

    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("SDKWORK_IM_GAME_ROOM_MESSAGE_RATE_LIMIT", "2");
    }

    let post = |client_msg_id: &str| {
        runtime.post_message(PostMessageCommand {
            tenant_id: "100001".into(),
            organization_id: "org_rate".into(),
            conversation_id: conversation_id.clone(),
            sender: Sender {
                id: "1".into(),
                kind: "user".into(),
                member_id: None,
                device_id: None,
                session_id: Some("s_game_host".into()),
                metadata: Default::default(),
            },
            client_msg_id: Some(client_msg_id.into()),
            message_type: MessageType::Standard,
            body: MessageBody {
                summary: Some("gg".into()),
                parts: vec![ContentPart::text("gg")],
                render_hints: Default::default(),
                reply_to: None,
            },
        })
    };

    post("game-rate-1").expect("first game message should post");
    post("game-rate-2").expect("second game message should post");
    let burst = post("game-rate-3").expect_err("third game message should hit rate limit");
    assert!(
        format!("{burst:?}").contains("rate limit"),
        "expected rate limit error, got: {burst:?}"
    );

    #[allow(unsafe_code)]
    unsafe {
        std::env::remove_var("SDKWORK_IM_GAME_ROOM_MESSAGE_RATE_LIMIT");
    }
}
#[test]
fn test_game_room_moderation_blocks_content_and_records_audit_evidence() {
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
    let runtime = ConversationRuntime::new(InMemoryJournal::default())
        .with_message_moderation(Arc::new(KeywordModerationProvider::new(vec![
            "forbidden-term".into(),
        ])))
        .with_moderation_audit_sink(sink.clone());
    let created = runtime
        .create_room_with_creator_kind(
            CreateRoomCommand {
                tenant_id: "100001".into(),
                organization_id: "org_moderation".into(),
                conversation_id: String::new(),
                room_id: "room_game_moderation".into(),
                room_kind: "game".into(),
                creator_id: "1".into(),
                max_members: None,
            },
            "user",
        )
        .expect("game room create");
    let conversation_id = created.conversation_id;

    let post = |client_msg_id: &str, text: &str| {
        runtime.post_message(PostMessageCommand {
            tenant_id: "100001".into(),
            organization_id: "org_moderation".into(),
            conversation_id: conversation_id.clone(),
            sender: Sender {
                id: "1".into(),
                kind: "user".into(),
                member_id: None,
                device_id: None,
                session_id: Some("s_moderation".into()),
                metadata: Default::default(),
            },
            client_msg_id: Some(client_msg_id.into()),
            message_type: MessageType::Standard,
            body: MessageBody {
                summary: Some(text.into()),
                parts: vec![ContentPart::text(text)],
                render_hints: Default::default(),
                reply_to: None,
            },
        })
    };

    let blocked = post("moderation-1", "please send forbidden-term now")
        .expect_err("blocked content must be rejected");
    assert!(
        format!("{blocked:?}").contains("blocked by moderation"),
        "unexpected moderation error: {blocked:?}"
    );
    post("moderation-2", "gg wp team").expect("clean message posts");

    let records = sink.records.lock().expect("records lock");
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].action, ModerationAction::Block);
    assert_eq!(records[0].reason_code.as_deref(), Some("blocked_term"));
    assert_eq!(records[0].conversation_id, conversation_id);
    assert_eq!(records[1].action, ModerationAction::Allow);
    assert!(!records[0].content_sha256.is_empty());
    assert_eq!(records[1].provider, "im.keyword_moderation.v1");
}