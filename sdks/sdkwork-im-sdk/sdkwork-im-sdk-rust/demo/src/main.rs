//! Complete game data-transfer demo for the generated Rust IM SDK.
//!
//! Declares a game transfer profile, maps it onto the generic data channel
//! policy and reserved metadata keys, publishes the uniform cross-language game
//! envelope, pulls and verifies retained messages, acknowledges delivery, and
//! deletes each demo channel.

use std::collections::HashMap;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

use im_sdk_generated::{
    AckDataMessagesRequest, AddDataMemberRequest, CreateDataChannelRequest, PublishDataMessageRequest,
    SdkworkConfig, SdkworkImClient, SdkworkError,
};
use serde_json::{Value, json};

const GAME_KEY_METADATA_KEY: &str = "sdkwork.game.key";
const SCENARIO_METADATA_KEY: &str = "sdkwork.data.scenario";
const SCHEMA_METADATA_KEY: &str = "sdkwork.data.schema";
const SCHEMA_VERSION_METADATA_KEY: &str = "sdkwork.data.schemaVersion";
const RESERVED_KEYS: [&str; 4] = [
    GAME_KEY_METADATA_KEY,
    SCENARIO_METADATA_KEY,
    SCHEMA_METADATA_KEY,
    SCHEMA_VERSION_METADATA_KEY,
];

#[derive(Clone)]
struct ScenarioDefaults {
    mode: &'static str,
    delivery_class: &'static str,
    allowed_protocols: &'static [&'static str],
}

fn scenario_defaults(scenario: &str) -> Result<ScenarioDefaults, String> {
    match scenario {
        "realtime-state" => Ok(ScenarioDefaults {
            mode: "group",
            delivery_class: "realtime",
            allowed_protocols: &["udp", "tcp", "quic", "websocket"],
        }),
        "reliable-event" => Ok(ScenarioDefaults {
            mode: "group",
            delivery_class: "standard",
            allowed_protocols: &["tcp", "quic", "websocket", "http"],
        }),
        "bulk-snapshot" => Ok(ScenarioDefaults {
            mode: "group",
            delivery_class: "bulk",
            allowed_protocols: &["tcp", "quic", "websocket", "http"],
        }),
        "broadcast-announcement" => Ok(ScenarioDefaults {
            mode: "broadcast",
            delivery_class: "standard",
            allowed_protocols: &["tcp", "websocket"],
        }),
        other => Err(format!("unsupported data transfer scenario: {other}")),
    }
}

fn validate_profile_token(field: &str, value: &str, max_bytes: usize) -> Result<String, String> {
    let normalized = value.trim();
    if normalized.is_empty() || normalized.len() > max_bytes {
        return Err(format!("{field} must contain 1 to {max_bytes} bytes."));
    }
    let mut bytes = normalized.bytes();
    let first = bytes.next().unwrap_or_default();
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return Err(format!("{field} must start with a lowercase letter or digit."));
    }
    if !normalized
        .bytes()
        .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(format!(
            "{field} must match [a-z0-9][a-z0-9._-]* (lowercase letters, digits, '.', '_' or '-')."
        ));
    }
    Ok(normalized.to_owned())
}

#[derive(Clone)]
struct GameDataProfile {
    game_key: String,
    scenario: String,
    schema: String,
    schema_version: u32,
    name: Option<String>,
    mode: Option<String>,
    direct_peer_principal_id: Option<String>,
    delivery_class: Option<String>,
    allowed_protocols: Option<Vec<String>>,
    ttl_ms: Option<String>,
    max_members: Option<i64>,
    max_payload_bytes: Option<String>,
    max_retained_messages: Option<i64>,
    metadata: HashMap<String, String>,
}

impl GameDataProfile {
    fn new(game_key: &str, scenario: &str, schema: &str) -> Self {
        Self {
            game_key: game_key.to_owned(),
            scenario: scenario.to_owned(),
            schema: schema.to_owned(),
            schema_version: 1,
            name: None,
            mode: None,
            direct_peer_principal_id: None,
            delivery_class: None,
            allowed_protocols: None,
            ttl_ms: None,
            max_members: None,
            max_payload_bytes: None,
            max_retained_messages: None,
            metadata: HashMap::new(),
        }
    }

    fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    fn mode(mut self, value: &str) -> Self {
        self.mode = Some(value.to_owned());
        self
    }

    fn direct_peer(mut self, value: &str) -> Self {
        self.direct_peer_principal_id = Some(value.to_owned());
        self
    }

    fn allowed_protocols(mut self, values: &[&str]) -> Self {
        self.allowed_protocols = Some(values.iter().map(|value| (*value).to_owned()).collect());
        self
    }

    fn ttl_ms(mut self, value: &str) -> Self {
        self.ttl_ms = Some(value.to_owned());
        self
    }

    fn max_members(mut self, value: i64) -> Self {
        self.max_members = Some(value);
        self
    }

    fn max_payload_bytes(mut self, value: &str) -> Self {
        self.max_payload_bytes = Some(value.to_owned());
        self
    }

    fn max_retained_messages(mut self, value: i64) -> Self {
        self.max_retained_messages = Some(value);
        self
    }

    fn metadata(mut self, key: &str, value: &str) -> Self {
        self.metadata.insert(key.to_owned(), value.to_owned());
        self
    }

    fn resolve(&self) -> Result<ResolvedProfile, String> {
        let game_key = validate_profile_token("gameKey", &self.game_key, 64)?;
        let schema = validate_profile_token("schema", &self.schema, 128)?;
        let defaults = scenario_defaults(&self.scenario)?;
        if self.schema_version == 0 {
            return Err("schemaVersion must be a positive integer.".into());
        }
        let mode = self.mode.clone().unwrap_or_else(|| defaults.mode.to_owned());
        let delivery_class = self
            .delivery_class
            .clone()
            .unwrap_or_else(|| defaults.delivery_class.to_owned());
        let direct_peer = if mode == "direct" {
            let peer = self
                .direct_peer_principal_id
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| "directPeerPrincipalId is required for direct channels.".to_owned())?;
            Some(peer.to_owned())
        } else {
            None
        };
        match self.scenario.as_str() {
            "realtime-state" if delivery_class != "realtime" => {
                return Err("scenario realtime-state requires deliveryClass \"realtime\".".into());
            }
            "reliable-event" if delivery_class != "standard" => {
                return Err("scenario reliable-event requires deliveryClass \"standard\".".into());
            }
            "bulk-snapshot" if delivery_class != "bulk" => {
                return Err("scenario bulk-snapshot requires deliveryClass \"bulk\".".into());
            }
            "broadcast-announcement" if mode != "broadcast" => {
                return Err("scenario broadcast-announcement requires mode \"broadcast\".".into());
            }
            "broadcast-announcement" if delivery_class != "standard" => {
                return Err("scenario broadcast-announcement requires deliveryClass \"standard\".".into());
            }
            _ => {}
        }
        for reserved in RESERVED_KEYS {
            if self.metadata.contains_key(reserved) {
                return Err(format!(
                    "metadata key {reserved} is managed by the game data profile helper."
                ));
            }
        }
        let allowed_protocols = self.allowed_protocols.clone().unwrap_or_else(|| {
            defaults
                .allowed_protocols
                .iter()
                .map(|value| (*value).to_owned())
                .collect()
        });
        if allowed_protocols.is_empty() {
            return Err("allowedProtocols must not be empty.".into());
        }
        let mut metadata = self.metadata.clone();
        metadata.insert(GAME_KEY_METADATA_KEY.to_owned(), game_key.clone());
        metadata.insert(SCENARIO_METADATA_KEY.to_owned(), self.scenario.clone());
        metadata.insert(SCHEMA_METADATA_KEY.to_owned(), schema.clone());
        metadata.insert(
            SCHEMA_VERSION_METADATA_KEY.to_owned(),
            self.schema_version.to_string(),
        );
        Ok(ResolvedProfile {
            game_key: game_key.clone(),
            scenario: self.scenario.clone(),
            schema,
            schema_version: self.schema_version,
            name: self
                .name
                .clone()
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| format!("{game_key}-{}", self.scenario)),
            mode,
            direct_peer_principal_id: direct_peer,
            delivery_class,
            allowed_protocols,
            ttl_ms: self.ttl_ms.clone(),
            max_members: self.max_members,
            max_payload_bytes: self.max_payload_bytes.clone(),
            max_retained_messages: self.max_retained_messages,
            metadata,
        })
    }
}

struct ResolvedProfile {
    game_key: String,
    scenario: String,
    schema: String,
    schema_version: u32,
    name: String,
    mode: String,
    direct_peer_principal_id: Option<String>,
    delivery_class: String,
    allowed_protocols: Vec<String>,
    ttl_ms: Option<String>,
    max_members: Option<i64>,
    max_payload_bytes: Option<String>,
    max_retained_messages: Option<i64>,
    metadata: HashMap<String, String>,
}

impl ResolvedProfile {
    fn create_request(&self) -> CreateDataChannelRequest {
        CreateDataChannelRequest {
            name: Some(self.name.clone()),
            mode: Some(self.mode.clone()),
            delivery_class: Some(self.delivery_class.clone()),
            allowed_protocols: Some(self.allowed_protocols.clone()),
            direct_peer_principal_id: self.direct_peer_principal_id.clone(),
            direct_peer_principal_kind: None,
            max_members: self.max_members,
            max_payload_bytes: self.max_payload_bytes.clone(),
            ttl_ms: self.ttl_ms.clone(),
            max_retained_messages: self.max_retained_messages,
            metadata: Some(self.metadata.clone()),
        }
    }

    fn envelope(&self, payload: Value) -> Value {
        json!({
            "schema": self.schema,
            "schemaVersion": self.schema_version,
            "gameKey": self.game_key,
            "sentAtMs": now_ms().to_string(),
            "payload": payload,
        })
    }
}

fn parse_envelope(value: &Value) -> Result<Value, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "game data envelope must be a JSON object.".to_owned())?;
    validate_profile_token(
        "gameKey",
        object.get("gameKey").and_then(Value::as_str).unwrap_or_default(),
        64,
    )?;
    validate_profile_token(
        "schema",
        object.get("schema").and_then(Value::as_str).unwrap_or_default(),
        128,
    )?;
    let schema_version = object
        .get("schemaVersion")
        .and_then(Value::as_u64)
        .filter(|value| *value > 0)
        .ok_or_else(|| "schemaVersion must be a positive integer.".to_owned())?;
    let sent_at_ms = object
        .get("sentAtMs")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
        .ok_or_else(|| "sentAtMs must be a non-negative decimal int64 string.".to_owned())?;
    if !object.contains_key("payload") {
        return Err("game data envelope requires payload.".to_owned());
    }
    let _ = (schema_version, sent_at_ms);
    Ok(value.clone())
}

fn profile_error(message: String) -> SdkworkError {
    SdkworkError::Serialization(serde_json::Error::io(io::Error::new(
        io::ErrorKind::InvalidInput,
        message,
    )))
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(input: &[u8]) -> String {
    let mut output = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let first = u32::from(chunk[0]);
        let second = chunk.get(1).copied().map(u32::from).unwrap_or(0);
        let third = chunk.get(2).copied().map(u32::from).unwrap_or(0);
        let combined = (first << 16) | (second << 8) | third;
        output.push(BASE64_TABLE[((combined >> 18) & 0x3f) as usize] as char);
        output.push(BASE64_TABLE[((combined >> 12) & 0x3f) as usize] as char);
        output.push(if chunk.len() > 1 {
            BASE64_TABLE[((combined >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            BASE64_TABLE[(combined & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    output
}

fn base64_value(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    let mut buffer = [0u8; 4];
    let mut length = 0usize;
    let mut padding = 0usize;
    for byte in input.bytes().filter(|byte| !byte.is_ascii_whitespace()) {
        if byte == b'=' {
            buffer[length] = 0;
            padding += 1;
            length += 1;
        } else {
            buffer[length] = base64_value(byte)
                .ok_or_else(|| "invalid base64 payload".to_owned())?;
            length += 1;
        }
        if length == 4 {
            let combined = (u32::from(buffer[0]) << 18)
                | (u32::from(buffer[1]) << 12)
                | (u32::from(buffer[2]) << 6)
                | u32::from(buffer[3]);
            output.push(((combined >> 16) & 0xff) as u8);
            output.push(((combined >> 8) & 0xff) as u8);
            output.push((combined & 0xff) as u8);
            length = 0;
        }
    }
    if length != 0 {
        return Err("invalid base64 payload length".to_owned());
    }
    if padding > output.len() {
        return Err("invalid base64 payload padding".to_owned());
    }
    output.truncate(output.len() - padding);
    Ok(output)
}

async fn pull_and_verify(
    client: &SdkworkImClient,
    channel_id: &str,
) -> Result<(), SdkworkError> {
    let page = client
        .data()
        .channels_messages_list(channel_id, Some(20), None)
        .await?;
    if page.items.is_empty() {
        println!("  channel {channel_id} has no retained messages to verify.");
        return Ok(());
    }
    let mut last_seq = "0".to_owned();
    for message in &page.items {
        let bytes = base64_decode(&message.payload).unwrap_or_default();
        let decoded: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        if let Err(error) = parse_envelope(&decoded) {
            println!("  envelope validation failed: {error}");
        }
        println!(
            "  pulled seq={} schema={} v{} game={}",
            message.seq,
            decoded.get("schema").and_then(Value::as_str).unwrap_or("-"),
            decoded.get("schemaVersion").and_then(Value::as_u64).unwrap_or(0),
            decoded.get("gameKey").and_then(Value::as_str).unwrap_or("-")
        );
        last_seq = message.seq.clone();
    }
    client
        .data()
        .channels_ack(
            channel_id,
            &AckDataMessagesRequest {
                acked_seq: last_seq,
            },
        )
        .await?;
    Ok(())
}

async fn run_scenario(
    client: &SdkworkImClient,
    profile: &GameDataProfile,
    payload: Value,
    peer_id: &str,
    protocol: &str,
) -> Result<(), SdkworkError> {
    let resolved = profile.resolve().map_err(profile_error)?;
    println!("\nScenario {} ({})", resolved.scenario, resolved.schema);
    let channel = client
        .data()
        .channels_create(&resolved.create_request())
        .await?;
    let channel_id = channel.channel_id.clone();
    let outcome: Result<(), SdkworkError> = async {
        let role = if resolved.scenario == "broadcast-announcement" {
            Some("subscriber")
        } else if resolved.mode != "direct" {
            Some("member")
        } else {
            None
        };
        if let Some(role) = role {
            client
                .data()
                .channels_members_create(
                    &channel_id,
                    &AddDataMemberRequest {
                        principal_id: peer_id.to_owned(),
                        principal_kind: None,
                        role: Some(role.to_owned()),
                    },
                )
                .await?;
        }
        let envelope = resolved.envelope(payload);
        let encoded = base64_encode(envelope.to_string().as_bytes());
        let published = client
            .data()
            .channels_messages_create(
                &channel_id,
                &PublishDataMessageRequest {
                    client_message_id: Some(format!("{}-{}", resolved.scenario, now_ms())),
                    delivery_class: Some(resolved.delivery_class.clone()),
                    protocol: Some(protocol.to_owned()),
                    priority: None,
                    content_type: Some("application/json".to_owned()),
                    payload: encoded,
                    ttl_ms: None,
                    exclude_device_id: None,
                },
            )
            .await?;
        println!(
            "  published seq={} bytes={} contentType={}",
            published.message.seq, published.message.payload_bytes, published.message.content_type
        );
        pull_and_verify(client, &channel_id).await
    }
    .await;
    if let Err(error) = client.data().channels_delete(&channel_id).await {
        println!("  cleanup failed for {channel_id}: {error}");
    }
    outcome
}

fn env(name: &str, fallback: Option<&str>) -> Result<String, String> {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(value.trim().to_owned()),
        _ => fallback
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("{name} is required.")),
    }
}

fn game_key() -> String {
    let raw = env("IM_GAME_KEY", Some("sdkwork-demo"))
        .unwrap_or_else(|_| "sdkwork-demo".to_owned())
        .to_lowercase();
    let filtered: String = raw
        .chars()
        .map(|character| {
            if character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || matches!(character, '.' | '_' | '-')
            {
                character
            } else {
                '-'
            }
        })
        .collect();
    let normalized = filtered.trim_start_matches(|character: char| !character.is_ascii_lowercase() && !character.is_ascii_digit());
    let candidate = if normalized.is_empty() {
        "sdkwork-demo"
    } else {
        normalized
    };
    candidate.chars().take(64).collect()
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base_url = env("IM_BASE_URL", Some("http://127.0.0.1:28080"))?;
    let auth_token = env("IM_AUTH_TOKEN", None)?;
    let access_token = env("IM_ACCESS_TOKEN", None)?;
    let peer_id = env("IM_DEMO_PEER_ID", Some("2"))?;
    let game = game_key();
    let suffix = format!("{:x}", now_ms());

    let client = SdkworkImClient::new(SdkworkConfig::new(base_url.clone()))?;
    client.set_auth_token(auth_token);
    client.set_access_token(access_token);
    println!("IM data transfer game demo base={base_url} game={game}");

    run_scenario(
        &client,
        &GameDataProfile::new(&game, "realtime-state", "game.demo.direct-state.v1")
            .name(format!("{game}-direct-{suffix}"))
            .mode("direct")
            .direct_peer(&peer_id)
            .allowed_protocols(&["udp", "tcp"])
            .ttl_ms("15000"),
        json!({"x": 10, "y": 20, "tick": 1}),
        &peer_id,
        "udp",
    )
    .await?;

    run_scenario(
        &client,
        &GameDataProfile::new(&game, "reliable-event", "game.demo.match-event.v1")
            .name(format!("{game}-group-{suffix}"))
            .mode("group")
            .allowed_protocols(&["tcp", "websocket", "http"])
            .max_members(8)
            .max_retained_messages(128)
            .metadata("demo.owner", "rust-sdk"),
        json!({"action": "move", "from": "e2", "to": "e4", "seq": 1}),
        &peer_id,
        "tcp",
    )
    .await?;

    let entities = (0..256)
        .map(|index| json!({"id": format!("e-{index}"), "x": index % 32, "y": index / 32}))
        .collect::<Vec<_>>();
    run_scenario(
        &client,
        &GameDataProfile::new(&game, "bulk-snapshot", "game.demo.replay-snapshot.v1")
            .name(format!("{game}-bulk-{suffix}"))
            .mode("group")
            .allowed_protocols(&["tcp", "websocket", "http"])
            .max_payload_bytes("1048576")
            .max_retained_messages(16)
            .metadata("demo.compression", "none"),
        json!({"room": "demo-room", "tick": 120, "entities": entities}),
        &peer_id,
        "tcp",
    )
    .await?;

    run_scenario(
        &client,
        &GameDataProfile::new(&game, "broadcast-announcement", "game.demo.arena-notice.v1")
            .name(format!("{game}-arena-{suffix}"))
            .mode("broadcast")
            .allowed_protocols(&["tcp", "websocket"])
            .max_members(1024)
            .metadata("demo.channel", "arena"),
        json!({"event": "season-start", "season": 3}),
        &peer_id,
        "websocket",
    )
    .await?;

    println!("\nIM data transfer game demo completed.");
    Ok(())
}
