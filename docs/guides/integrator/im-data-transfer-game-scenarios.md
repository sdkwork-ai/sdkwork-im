# IM Data Transfer Game Scenarios And Custom Profiles

Status: active
Owner: `im-platform`
Updated: 2027-01-02
Specs:
`../../../sdkwork-specs/API_SPEC.md` section 13.6,
`specs/IM_DATA_TRANSFER_SPEC.md`

This guide explains how games use the unified Sdkwork IM data transfer plane:
which application scenario maps to which delivery tier and channel mode, how a
game declares its own transfer capability without changing the server, how the
uniform game data envelope travels across languages and transports, and where
the complete runnable demo for each SDK language lives.

The transport, scope isolation, rate limiting, retention, and wire contract
remain owned by the generic server runtime
([`specs/IM_DATA_TRANSFER_SPEC.md`](../../../specs/IM_DATA_TRANSFER_SPEC.md)).
This guide adds only the application-scenario and game-profile contract on top
of that runtime.

## 1. Design Goal: Unified Transfer, Game-Owned Payloads

High cohesion and low coupling are achieved by splitting responsibilities at a
single boundary:

| Layer | Owns | Must not own |
| --- | --- | --- |
| Server data transfer runtime | Channel modes, tiers, protocol allow-lists, membership/roles, tenant-scope isolation, rate limits, retention, ACK cursor, fragment/chunk transport, metadata validation | Any game name, rule, event type, or payload schema |
| SDK profile helper / demo | Game `gameKey`, scenario choice, schema and schema version, limits, game-private metadata, payload envelope | A second transport, a custom HTTP endpoint, direct socket handling, or server-side policy forks |
| Game code | Business payload inside `payload` | Auth headers, tenant selectors, raw HTTP, or manual base64 envelopes outside the language helper |

A game may customize its transfer capability through a **profile** (scenario
plus schema plus policy overrides and game-owned metadata). The profile is
mapped onto the same generic channel model and the same reserved metadata keys
in every SDK language. No server code branch is added per game.

## 2. Scenario Catalog

Games choose one of four built-in scenarios. Each scenario fixes the delivery
tier and suggests defaults; the server validates the scenario/tier/mode
consistency so a game cannot accidentally put a reliable event on a
best-effort-only policy or claim a broadcast scenario on a group channel.

| Scenario | Channel mode | Tier | Default protocols | Typical game use | Delivery / recovery |
| --- | --- | --- | --- | --- | --- |
| `realtime-state` | `direct`, `group` | `realtime` | `udp`, `tcp`, `quic`, `websocket` | Player position, input ticks, aim/velocity, fast-changing room state | Best-effort low latency; drop-oldest; no HTTP; monotonic tick inside payload if gap detection is needed |
| `reliable-event` | `direct`, `group`, `broadcast` | `standard` | `tcp`, `quic`, `websocket`, `http` | Chess moves, card plays, turn actions, match score/finish, chat-like game events | Reliable ordered retention; idempotent `clientMessageId`; cursor pull + ACK recovery |
| `bulk-snapshot` | `direct`, `group`, `broadcast` | `bulk` | `tcp`, `quic`, `websocket`, `http` | Replay file, map/world snapshot, match result dump, asset manifest | Large payloads on the isolated bulk lane; longer TTL; HTTP publish for >8 MiB; pull + ACK |
| `broadcast-announcement` | `broadcast` | `standard` | `tcp`, `websocket` | Server maintenance notice, season start, arena rules, global scoreboard announcement | Owner/publisher-only fanout to self-joined subscribers; retained for late joiners |

Additional policy that a game can customize within its profile:

- `directPeerPrincipalId` for a 1:1 direct channel (for example a private match
  room between two players).
- `allowedProtocols` as a subset of protocols valid for the chosen tier
  (`realtime-state` cannot allow `http`).
- `maxMembers`, `ttlMs`, `maxPayloadBytes`, `maxRetainedMessages` within
  server-configured caps.
- `metadata` for game-owned policy hints (for example `"chess.variant":
  "standard"` or `"demo.region": "cn-east"`), captured by the game from its
  server or match rules.

The four scenarios cover most games; a game with a new payload type or game
mode still uses one of them and distinguishes itself by `gameKey`, `schema`,
`schemaVersion`, and its own metadata keys. Supporting a genuinely new delivery
semantics is a platform change to the generic server contract, not a game-level
fork.

## 3. Game Profile Contract

### 3.1 Reserved Metadata Keys

Every game profile writes four reserved metadata keys on the channel create or
update request. They are validated by the server runtime on both create and
update:

| Metadata key | Meaning | Validation |
| --- | --- | --- |
| `sdkwork.game.key` | Stable game identifier | 1..64 bytes, lowercase `[a-z0-9][a-z0-9._-]*` |
| `sdkwork.data.scenario` | One of the four scenario names | Must be one of the catalog values; must match mode/tier/protocol rules |
| `sdkwork.data.schema` | Logical payload schema identifier | 1..128 bytes, lowercase `[a-z0-9][a-z0-9._-]*` |
| `sdkwork.data.schemaVersion` | Positive schema version integer | Positive base-10 integer (`1`, `2`, ...) |

Rules:

- Reserved keys are managed by the SDK profile helper; passing them again in
  game-private `metadata` is rejected by the helper.
- Other metadata keys remain game-owned and are opaque to the server, subject
  to the existing metadata entry count and value length limits.
- Both create and update validate the profile against the next effective mode,
  tier, and protocol list. Updating a channel to a tier or mode inconsistent
  with its existing scenario is rejected with `data_request_invalid` (`400`).
- Metadata is persisted on the channel and returned by retrieve/list/update, so
  any client language can reconstruct the profile and payload schema.

Server validation is generic: it matches scenario names to tier/mode rules and
token formats only. It never reads or dispatches on game-specific metadata keys
or payload internals.

### 3.2 Profile Override Rules

| Field | Default | Override behavior |
| --- | --- | --- |
| `mode` | `group` (except `broadcast-announcement` -> `broadcast`) | `broadcast-announcement` requires `broadcast`; `direct` requires `directPeerPrincipalId` |
| `deliveryClass` | Scenario tier | Must equal the scenario tier |
| `allowedProtocols` | Scenario protocol list | Must be non-empty and valid for the tier; `realtime-state` rejects `http` |
| `name` | `<gameKey>-<scenario>` | Optional channel name |
| `ttlMs`, `maxMembers`, `maxPayloadBytes`, `maxRetainedMessages` | Server tier/mode defaults | Optional bounds enforced by the server config caps; `maxPayloadBytes` and `ttlMs` are decimal int64 strings on the wire |
| `schemaVersion` | `1` | Positive integer |
| `metadata` | empty | Any game-owned string map not containing reserved keys |

## 4. Uniform Game Data Envelope

Every language demo and helper uses the same JSON envelope for game payloads
published with `contentType: "application/json"`:

```json
{
  "schema": "game.chess.move.v1",
  "schemaVersion": 1,
  "gameKey": "chess",
  "sentAtMs": "1735800000000",
  "payload": { "from": "e2", "to": "e4" }
}
```

| Field | Type | Rule |
| --- | --- | --- |
| `schema` | string | Same token as `sdkwork.data.schema` |
| `schemaVersion` | positive integer | Same value as `sdkwork.data.schemaVersion` |
| `gameKey` | string | Same token as `sdkwork.game.key` |
| `sentAtMs` | decimal string | Non-negative int64, generated at send time; kept as a string to avoid JS number rounding |
| `payload` | object / array / scalar | Game-owned business data; transport treats it as opaque bytes |

Rules:

- The envelope is UTF-8 JSON, base64-encoded as the channel message `payload`
  on HTTP and CCP JSON; live stream helpers encode it automatically.
- `sentAtMs` and every other 64-bit numeric wire field are decimal strings
  ([API_SPEC section 13.6](../../../sdkwork-specs/API_SPEC.md)). Never round-trip
  ids, sequence numbers, or timestamps through a JavaScript `number`.
- For binary payloads, the channel profile identifies the game/scenario/schema
  and the message bytes remain raw binary with an explicit `contentType`; games
  that need cross-language self-description should prefer the JSON envelope or
  document their binary framing in the schema.
- Receivers validate the envelope fields before dispatching to game logic and
  use `schemaVersion` for backward/forward compatibility.

## 5. Server And Client Interaction

1. **Profile resolution (client):** the game builds a profile (game key,
   scenario, schema, optional overrides/metadata). The SDK helper validates
   tokens and scenario/tier/mode consistency and emits the generic channel
   create request with the reserved metadata keys.
2. **Channel create/update (server):** the server validates the token formats,
   scenario rules, protocol/tier compatibility, limits, and tenant/organization
   scope, then persists channel policy and metadata.
3. **Membership and subscription:** direct channels include both peers on
   create; group channels add members through the members API; broadcast
   subscribers self-join as `subscriber`. Live clients subscribe with CCP
   `data.subscribe`; HTTP clients can pull without a live link.
4. **Publish (client -> server):** HTTP `POST /im/v3/api/data/channels/{id}/messages`
   or CCP `data.publish` / `data.publish.chunk` carries the base64 envelope and
   publish options (`clientMessageId`, `deliveryClass`, `protocol`, `ttlMs`).
5. **Policy enforcement and fanout (server):** the runtime validates protocol
   against the channel allow-list, rate limits per principal, idempotency by
   `(sender, clientMessageId)`, payload caps, and then queues or fans out on the
   channel's isolated realtime/standard/bulk lane. Stream pushes larger than
   128 KiB use `data.fragment`; UDP uses fragment reassembly and checksum.
6. **Pull and ACK (client <-> server):** standard/bulk clients call HTTP
   `listMessages` or live `data.pull` using a cursor/after-sequence, validate
   each envelope, apply game logic, then ACK the latest applied `seq`. ACK
   cursors are monotonic and recovered after reconnect while retained.
7. **Cleanup or lifecycle:** owners update policy/metadata (`PATCH`) or delete
   the channel; expired messages advance `trimmedThroughSeq`. On reconnects,
   clients resume from their saved sequence and respect `Retry-After` /
   `retryAfterMs` for rate limits.

### 5.1 Transport Mapping

| Action | HTTP generated API | Live CCP (TS/Flutter composed) |
| --- | --- | --- |
| Create profile channel | `data.channels.create` / `client.data.createGameChannel` | Not available (channels are HTTP-managed) |
| Add member/subscriber | `data.channels.members.create` | Not available |
| Publish envelope | `data.channels.messages.create` / `publishGameJson` | `data.publish` via `live.data.publishJson` with envelope body |
| Pull retention | `data.channels.messages.list` | `data.pull` -> `onWindow` |
| Acknowledge | `data.channels.ack` | `data.ack` -> `onAcked` |
| Receive pushes | Poll pull | `data.frame` -> `onFrame`, `data.fragment` reassembled, `onError` for failures |

## 6. Game Recipes

### 6.1 MOBA / Action Arena State (`realtime-state`)

- Create a `group` channel with `scenario: "realtime-state"`, schema
  `game.moba.position.v1`, protocol list including `udp`, small payload cap,
  short `ttlMs`.
- Publish per-tick envelopes with `protocol: "udp"`, no `clientMessageId`
  dependence for stale frames; include tick/entity id in payload and drop stale
  ticks in game logic.
- Put durable match results on a separate `reliable-event` channel; do not use
  realtime for results or replays.

### 6.2 Turn-Based Chess / Card Match (`reliable-event`)

- Create a `group` or `direct` channel with `scenario: "reliable-event"`,
  schema `game.chess.move.v1`, `allowedProtocols: ["tcp", "websocket", "http"]`.
- Publish each move with a stable `clientMessageId` (for example
  `move-<ply>`), so retries are idempotent.
- On reconnect pull with the last applied sequence, validate
  `schemaVersion`, apply missed moves in order, and ACK the final sequence.
- Game-specific rules (variant, time control) go into game-owned metadata keys
  such as `chess.variant`; they do not change the transport.

### 6.3 Replay / World Snapshot (`bulk-snapshot`)

- Create a channel with `scenario: "bulk-snapshot"`, schema
  `game.replay.snapshot.v1`, an explicit `maxPayloadBytes` within server caps,
  and low `maxRetainedMessages`.
- Use HTTP `publishBytes`/generated message create for large snapshots; live
  stream publish auto-chunks above 32 KiB up to 8 MiB, larger payloads use HTTP.
- Store a manifest or checkpoint in the envelope payload and use pull + ACK on
  the receiving client after persisting locally.

### 6.4 Arena / Season Announcements (`broadcast-announcement`)

- Create a `broadcast` channel with `scenario: "broadcast-announcement"`,
  schema `game.world.notice.v1`, `deliveryClass: "standard"`.
- Subscribers self-join with role `subscriber`; only owner/publisher roles
  publish. Use `realtime` broadcast only for ephemeral scoreboard ticks and a
  separate standard channel for retained notices.

## 7. SDK Language Mapping And Complete Demos

| Language | SDK / helper surface | Complete demo |
| --- | --- | --- |
| TypeScript | `@sdkwork/im-sdk`: `ImDataModule.createGameChannel`, `publishGameJson`, `resolveImDataGameProfile`, `createImGameDataEnvelope`, `parseImGameDataEnvelope`, `IM_DATA_PROFILE_METADATA_KEYS` | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/demo/data_transfer_game_demo.ts` |
| Flutter / Dart | `im_sdk_composed`: `ImDataGameProfile`, `resolveImDataGameProfile`, `createImDataGameChannelRequest`, `createImGameDataEnvelope`, `parseImGameDataEnvelope` | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/composed/im_sdk_composed/example/data_transfer_game_demo.dart` |
| Python | Generated `client.data.channels.*` plus profile/envelope helpers in demo | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/demo/data_transfer_game_demo.py` |
| Java | Generated `client.getData()` plus profile/envelope helpers in demo | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/demo/DataTransferGameDemo.java` |
| Kotlin | Generated `client.data_` plus profile/envelope helpers in demo | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-kotlin/demo/DataTransferGameDemo.kt` |
| Rust | Generated `client.data()` plus profile/envelope helpers in demo crate | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-rust/demo/` |
| Go | Generated `client.Data` plus profile/envelope helpers in demo | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-go/demo/main.go` |
| C# | Generated `client.Data` plus profile/envelope helpers in demo | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-csharp/demo/DataTransferGameDemo.cs` |
| Swift | Generated `client.data` plus profile/envelope helpers in demo | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-swift/demo/DataTransferGameDemo.swift` |

Each demo declares the same four scenario profiles, wraps payloads in the same
envelope, verifies pulled envelopes, ACKs, and deletes its demo channels. The
TypeScript and Flutter composed SDKs also expose the live CCP data stream demo
path (optional `IM_ENABLE_LIVE=1`).

### 7.1 TypeScript helper example

```ts
const profile = {
  gameKey: 'chess',
  scenario: 'reliable-event' as const,
  schema: 'game.chess.move.v1',
  schemaVersion: 1,
  maxMembers: 8,
  maxPayloadBytes: '262144',
  maxRetainedMessages: 256,
  metadata: { 'chess.variant': 'standard' },
};

const channel = await client.data.createGameChannel(profile);
await client.data.publishGameJson(channel.channelId, profile, {
  from: 'e2',
  to: 'e4',
}, { clientMessageId: 'move-1', protocol: 'tcp' });

const page = await client.data.listMessages(channel.channelId, { pageSize: 20 });
const envelope = parseImGameDataEnvelope(decodeDataPayload(page.items[0].payload));
await client.data.ack(channel.channelId, page.items.at(-1)?.seq ?? '0');
```

### 7.2 Flutter helper example

```dart
const profile = ImDataGameProfile(
  gameKey: 'chess',
  scenario: ImDataGameScenario.reliableEvent,
  schema: 'game.chess.move.v1',
  maxMembers: 8,
  maxPayloadBytes: '262144',
  maxRetainedMessages: 256,
  metadata: <String, String>{'chess.variant': 'standard'},
);

final created = await client.data.channelsCreate(
  createImDataGameChannelRequest(profile),
);
final channelId = (created?.data as Map)['item']['channelId'] as String;
final envelope = createImGameDataEnvelope(profile, <String, dynamic>{
  'from': 'e2',
  'to': 'e4',
});
```

## 8. Verification

Run the narrow checks for the touched surface from the repository root:

```bash
cargo test -p sdkwork-im-data-transfer --test data_transfer_runtime_test transfer_profiles
cargo test -p session-gateway --test data_transfer_http_test data_channel_http_supports_game_defined_transfer_profiles
pnpm exec tsc -p sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/tsconfig.json
node --test sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/tests/data-transfer.test.mjs
(cd sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/composed/im_sdk_composed && flutter test test/data_transfer_profile_test.dart)
python -m py_compile sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/demo/data_transfer_game_demo.py
node ../sdkwork-specs/tools/sync-agent-tenant-identity-standard.mjs --root . --check
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
```

The server tests prove create/update validation, metadata round-trip,
scenario/tier/mode rejection, and publish/pull over HTTP; the SDK tests prove
profile resolution, reserved-key conflict rejection, envelope round-trip, and
generated channel request mapping.

## 9. Related Documents

- [IM data transfer specification](../../../specs/IM_DATA_TRANSFER_SPEC.md)
- [IM data transfer SDK integration guide](im-data-transfer-sdk-integration.md)
- [IM data transfer developer guide](../im-data-transfer.md)
- [Game chat solution](../game-chat-solution.md)
- [IM application demo modules](im-app-demo-modules.md)
- [Data transfer architecture decision](../../architecture/decisions/ADR-20270102-im-data-transfer-engine.md)
- [SDK integration skill](../../../sdks/sdkwork-im-sdk/skills/im-sdk-integration/SKILL.md)
