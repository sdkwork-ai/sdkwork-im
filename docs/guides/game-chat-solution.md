# Game Chat And In-Game Communication Solution

Status: active
Owner: `im-platform`
Audience: game server integrators, game client developers, IM operators
Contracts: [`IM_DATA_TRANSFER_SPEC.md`](../../specs/IM_DATA_TRANSFER_SPEC.md),
[`im-data-transfer.md`](im-data-transfer.md),
[`sdkwork-im-im.openapi.yaml`](../../apis/open-api/im/sdkwork-im-im.openapi.yaml)

This guide describes the production integration pattern for game dialogue and
in-game communication on SDKWork IM. It covers match/team chat, lobby and world
channels, guild/community rooms, quick chat, emotes, system notices, gameplay
state channels, reconnect/catch-up, moderation, rate limits, and capacity
planning for many concurrently online players.

## 1. Communication Surfaces

Use one of two IM primitives depending on the delivery guarantee required.

| Workload | IM primitive | Delivery contract |
| --- | --- | --- |
| Match chat, team chat, private chat, lobby chat, guild/community chat | Conversation-backed room (`live` / `chat` / `game`) | Durable ordered `message_seq`, membership authorization, read cursors, history pagination, offline catch-up |
| World/announcement broadcast with thousands of readers | `live` room conversation or `broadcast` data channel | Durable room history for chat; low-latency datagram/stream fanout for high-frequency notices |
| Player position, match ticks, combat events, emote animation state | Data transfer channel (`realtime` tier) | Best-effort low-latency UDP/TCP/QUIC/WebSocket with drop-oldest isolation |
| Inventory sync, match checkpoints, reliable game events | Data transfer channel (`standard` tier) | Ordered, retained, ACK cursor, pull recovery |
| Replay/blob/bulk snapshots | Data transfer channel (`bulk` tier) | Low-priority isolated lane, larger payloads, never starves realtime |

The room is always a binding over a normal IM Conversation
(`ConversationBusinessBinding`), so message history, realtime events, audit,
membership, and search use the same conversation timeline. Do not create a
second game-only message store.

### Room kinds and capacity

| `roomKind` | Default capacity | Intended game scenario |
| --- | ---: | --- |
| `game` | 8 | Match room, squad/team room (for example MOBA 5v5, battle royale squad, card table) |
| `chat` | 1,000 | Lobby, guild, alliance, social hub, tournament discussion |
| `live` | 10,000 | World channel, live event, tournament broadcast with large audience |

`POST /im/v3/api/chat/rooms` accepts an optional `maxMembers` in the range `2`
through the room kind default. A squad room can therefore request 4 seats, a
custom 2-player duel room 2 seats, and a guild room up to 1,000 seats. Capacity
is enforced atomically in the room runtime on `enter`; a full room rejects the
next admission with `403` and does not create a partial member.

The server derives the canonical room conversation id (`r_...`) when
`conversationId` is omitted. Clients must treat `conversationId` as an opaque
server-owned identifier.

## 2. End-to-End Match Room Flow

1. **Create the room** with `rooms.create` (`roomKind: "game"`,
   optional `maxMembers`, unique `roomId` per match).
2. **Players enter** with `rooms.enter`. The creator is the owner; joining
   players are participants. Repeated `enter` by an active member is idempotent.
3. **Subscribe to realtime scope** `{ scopeType: "conversation", scopeId:
   conversationId }` on the authenticated WebSocket session to receive
   `message.posted` and membership events.
4. **Send chat** through the room message endpoint
   (`POST /im/v3/api/chat/rooms/{roomId}/messages`) or the equivalent
   conversation message endpoint when only `conversationId` is available.
   `GET /im/v3/api/chat/rooms/{roomId}/messages` pages room history with the same
   opaque cursor contract. Use a stable `clientMsgId` (for example
   `${matchId}:${playerId}:${round}:${counter}`) so retries after network loss
   are idempotent and never create duplicates.
5. **Send structured game messages** as `DataPart` content:
   - Moves/actions: `urn:sdkwork:sdkwork-im:message:custom:game.{gameKey}`
     (for example `...game.chess.move`). The game service validates gameplay
     legality; IM persists and fans out the message.
   - Quick chat: `urn:sdkwork:sdkwork-im:message:custom:game.quick_chat`
     with a compact JSON payload such as
     `{"phraseId":"attack_mid","locale":"en-US"}`.
   - Emotes/stickers: `urn:sdkwork:sdkwork-im:message:custom:game.emote`
     with `{"emoteId":"gg","slot":1}`.
   - System notices: `urn:sdkwork:sdkwork-im:message:custom:game.system_notice`
     with `{"noticeId":"match_start","text":"Match starting"}`.
   Clients should render quick chat/emotes from their local localization table
   keyed by `phraseId`/`emoteId`; do not send untrusted display HTML. IM keeps
   the canonical custom schema prefix, so any future game-specific schema stays
   namespaced and auditable. Message history derives readable summaries for
   these schemas (`Quick chat: attack_mid`, `Emote: gg`,
   `Notice: Match starting`) so inbox previews and room lists stay meaningful.
   The PC composed `RoomService` exposes `postGameQuickChat`, `postGameEmote`,
   and `postGameSystemNotice` helpers that build these payloads.
   The room owner can archive a finished room conversation through the existing
   `POST /app/v3/api/chat/conversations/{conversationId}/archive` lifecycle. 
6. **On disconnect**, the client reconnects with the same session credentials,
   resumes realtime subscriptions from its last acknowledged cursor, and pages
   `messages.list` with `afterSeq`/`beforeSeq` for missed room history.
7. **Leave** with `rooms.leave` when the match ends. Leaving keeps the durable
   conversation history subject to retention policy; it is not a delete.
8. **Manage rooms**: owners list active rooms with `GET /im/v3/api/chat/rooms`
   (cursor pagination), adjust capacity with `PATCH /im/v3/api/chat/rooms/{roomId}`
   (`maxMembers`, never below the active member count), and dissolve a finished
   room with `POST /im/v3/api/chat/rooms/{roomId}/dissolve`; dissolve archives
   the bound conversation so the room disappears from the active room list.

## 3. Lobby, Guild, And World Channels

Use the room kind matching the audience size and write pattern:

- **Lobby / guild / alliance**: create `chat` room once, enter on login or when
  the player opens the channel, and leave when the player leaves the guild or
  lobby to keep active member counts accurate. Owners/admins manage membership
  and announcements through the existing conversation/membership APIs.
- **World channel**: create a `live` room with default 10,000 capacity. Message
  posting is rate limited per player (`SDKWORK_IM_LIVE_ROOM_MESSAGE_RATE_LIMIT`,
  default 5 messages/second) so a world channel absorbs bursts without lock
  amplification. For more than 10,000 concurrent players or very high message
  rates, shard the world into multiple `live` rooms/canonical shard ids
  (`world-{region}-{shard}`) and route each player to a shard; broadcast
  platform notices through `system` messages or a `broadcast` data channel.
- **High-frequency presence/emotes/world ticks**: do not write these into chat
  history. Publish them on a `realtime` data channel. Use `broadcast` mode for
  owner/publisher-only notices and `group` mode for match/team state.

## 4. High-Concurrency And Large-Online Capacity Model

### 4.1 Hot-path design

- **Per-channel fanout index**: a data channel publish iterates only links
  subscribed to that channel (`O(subscribers on channel)`), never all links on
  the gateway node. Subscriber entries are weak references cleaned on unlink or
  lazily on publish, preventing memory growth under churn.
- **Per-channel serialization**: sequence allocation and ordered fanout for one
  channel serialize on that channel cell; different channels progress in
  parallel across DashMap shards. Keep world broadcasts in a small number of
  dedicated channels rather than one giant all-purpose channel.
- **Bounded queues and backpressure**: `realtime` uses drop-oldest bounded
  queues; `standard`/`bulk` drop-newest and remain recoverable from retained
  history via cursor pull and ACK. A slow or stalled client cannot block the
  room or other players.
- **Bounded rate-limit memory**: per-player publish buckets are bounded LRU
  maps (default 50,000 entries) and room chat rate-limit buckets are bounded
  and evict expired/oldest entries. A million ephemeral guest ids cannot grow
  memory without bound.
- **Rate-limit isolation**: data publish buckets are keyed by tenant,
  organization, and principal; room chat buckets are keyed by room kind, tenant,
  conversation, principal kind, and principal id. Two players with the same
  external id in different applications/organizations never share a quota.
- **Transport choice**: prefer UDP for `realtime` state where loss is
  acceptable; use WebSocket/TCP/QUIC for reliable room chat and `standard` data
  channels. UDP session tokens are bound to the authenticated source address;
  address changes require re-authentication. Large payload pushes are fragmented
  with checksums and bounded reassembly; oversized stream pulls end early with
  `hasMore=true` instead of exceeding frame limits.

### 4.2 Chat rate limits

| Runtime knob | Default | Bounds |
| --- | --- | --- |
| `SDKWORK_IM_LIVE_ROOM_MESSAGE_RATE_LIMIT` | 5/s | 1..60/s |
| `SDKWORK_IM_CHAT_ROOM_MESSAGE_RATE_LIMIT` | 20/s | 1..60/s |
| `SDKWORK_IM_GAME_ROOM_MESSAGE_RATE_LIMIT` | 10/s | 1..60/s |
| `SDKWORK_IM_ROOM_MESSAGE_RATE_LIMIT_MAX_BUCKETS` | 50,000 | bounded map |

Over-limit room posts fail with `403` permission denied; data publish over-limit
fails with `data_rate_limited` and `retryAfterMs` (HTTP `429` with `Retry-After`).

### 4.3 Horizontal scale deployment

Run multiple stateless session-gateway/API replicas behind the ingress and route
players to a gateway by consistent hash or game-server assignment for a given
match/world shard. Use the existing session-gateway route/realtime cluster plane
and shared PostgreSQL durability for conversations.

Data transfer channels support cross-node replication over the cluster bus:
every channel create/update/delete, member change, published frame, and ACK
cursor emits a `DataTransferClusterEvent` on the Redis broadcast topic
`cluster:broadcast:data_transfer`. Session-gateway nodes subscribe to that topic
alongside their route channel and apply remote events through
`DataTransferRuntime::apply_cluster_event`; a frame published on node A is
appended once by sequence number on node B and fanned out to node B's local
channel subscribers. Snapshot persistence is enabled with
`SDKWORK_IM_DATA_TRANSFER_SNAPSHOT_PATH` (atomic JSON snapshot restore on
startup; `DataTransferSnapshotStore` is the extension point for an external
database-backed implementation) and the node identity is
`SDKWORK_IM_DATA_TRANSFER_NODE_ID`. Because the Redis cluster bus requires a
reachable Redis deployment, standalone PostgreSQL-only development profiles
fall back to per-node in-memory state without the broadcast transport; for
those profiles keep match/shard affinity or configure the cluster bus for
multi-replica game state. Expose the per-caller data stats and gateway metrics
to autoscaling and alerting; never publish player IDs as metric labels.

### 4.4 Measured capacity evidence

The remote release probe `massive_player_load -- 100000 10` registers 100,000
links and subscribes them to one broadcast channel, then publishes 10 realtime
frames. Recorded result (`docs/release/capacity-evidence/2027-01-02-data-channel-100k-links.json`):
1,000,000/1,000,000 expected deliveries, 0 stalled/dropped, publish p50
29.8 ms, p95/p99 49.2 ms, full publish window 331.7 ms. This is single-node
engine evidence; production capacity planning still requires a multi-node
network load test (steady state plus >= 3x expected peak, p95 budgets, and
gateway CPU/memory/connection metrics) in the target deployment.

## 4.5 IM Cloud Application Game Rooms

IM Cloud ships tenant/application/environment-scoped game room endpoints for
game backends that provision rooms through an application server key and admit
players through application user tokens. A game room is stored as an
application group conversation carrying the reserved
`sdkwork.gameRoom` settings payload (`gameId` + `metadata`), so messages,
membership, read cursors, and sync events reuse the existing cloud
conversation pipeline without a second message authority.

| Operation | Path | Auth | Behavior |
| --- | --- | --- | --- |
| `cloudGameRooms.list` | `GET /im/v3/api/cloud/game_rooms` | server key | Cursor page of rooms in the credential's tenant/application/environment, optional `status=active\|dissolved` |
| `cloudGameRooms.create` | `POST /im/v3/api/cloud/game_rooms` | server key | Create room from `gameId`, `name`, `ownerUserId`, optional `memberUserIds`, `maxMembers`, `metadata`; validates users are active app users |
| `cloudGameRooms.retrieve` | `GET /im/v3/api/cloud/game_rooms/{roomId}` | server key | Fetch one room in scope |
| `cloudGameRooms.update` | `PATCH /im/v3/api/cloud/game_rooms/{roomId}` | server key | Update `name`, `maxMembers` (never below active member count), `metadata` |
| `cloudGameRooms.delete` | `DELETE /im/v3/api/cloud/game_rooms/{roomId}` | server key | Dissolve room, mark members left, retain settings for audit |
| `cloudClient.gameRooms.list` | `GET /im/v3/api/cloud/client/game_rooms` | user token | List active game rooms in the user's application scope |
| `cloudClient.gameRooms.join` | `POST /im/v3/api/cloud/client/game_rooms/{roomId}/join` | user token | Idempotent join with atomic capacity check; full room returns `409` |
| `cloudClient.gameRooms.leave` | `POST /im/v3/api/cloud/client/game_rooms/{roomId}/leave` | user token | Leave room (owner must dissolve instead) |

All queries bind `tenant_id`, `organization_id`, `application_id`, and
`environment` from the verified credential; a room created in one application
or environment is not visible from another. Chat inside a cloud game room uses
the existing client conversation message endpoints with the room's
`conversationId`.

### 4.6 Voice Chat And Call Signaling

Game voice communication follows the SDKWork ownership boundary:

- **Voice messages** are durable conversation media messages with
  `message_type = voice`; clients upload audio through the composed Drive
  uploader and reference the returned Drive node. IM stores, orders, pages, and
  moderates the message timeline; retention and playback use the same history
  cursor contract.
- **Live voice/video calls** use IM call signaling (`calls.sessions.create`,
  `invite`, `accept`, `reject`, `end`, `signals.list/create`, and
  `credentials.create/refresh`). IM owns session state, signaling events,
  authorization, and RTC participant credential issuance. Media capture,
  codec, device, and provider runtime come from `sdkwork-rtc` only; do not
  ship an RTC media SDK inside `sdkwork-im`.
- All 9 generated language SDKs expose the same call-signaling operations. The
  TypeScript consumer facade adds `client.calls.start()`, `invite()`,
  `accept()`, `reject()`, `end()`, `sendSignal()`, `listSignals()`,
  `issueParticipantCredential()`, `refreshParticipantCredential()`, and
  `subscribe()` for incoming call state. PC `CallService` and H5 `VoiceCall` /
  `VideoCall` surfaces already use this signaling contract with a `voice` mode
  that publishes audio only.
- Multi-provider / multi-voice-engine selection is a `sdkwork-rtc` provider
  concern (for example Volcengine and other approved providers); game code
  chooses the provider through that SDK rather than calling provider HTTP/Web
  RTC endpoints directly from `sdkwork-im`.

## 5. Security, Moderation, And Abuse Controls

- **Authentication/authorization**: every room and data call resolves verified
  tenant/organization/principal context. Membership checks run on enter, post,
  publish, pull, and ACK. Broadcast data channels restrict publish to owner or
  publisher roles; players join as subscribers.
- **Mute / kick / ownership**: conversation membership supports roles, owner
  transfer, and member mute (`postingRestricted`/`muteUntil`). Muted players
  receive `403` on room post. Kick with member removal; never trust a client
  supplied identity or room scope.
- **Rate limiting and payload bounds**: enforce the chat limiter and data tier
  payload caps in addition to edge IP/gateway limits. Room ids, principal ids,
  client message ids, metadata keys, and payload sizes are bounded.
- **Game authority boundary**: IM stores and delivers game messages/events; the
  customer game service validates move legality, anti-cheat, match result, and
  economy. IM never executes game rules or accepts client-forged system notices
  as gameplay authority.
- **Moderation integration**: conversation sends run through the
  `MessageModerationProvider` boundary (`im_domain_core::moderation`) before
  message persistence. The built-in `KeywordModerationProvider` can be
  configured with `SDKWORK_IM_MODERATION_BLOCKED_TERMS`; external moderation
  adapters implement the same typed provider trait and return
  allow/redact/block decisions with provider request ids and categories. Every
  evaluation emits a `ModerationAuditRecord` through `ModerationAuditSink`
  (structured `im.message.moderation` log by default) containing a content
  SHA-256 hash instead of raw rejected text; blocked messages never reach the
  timeline, and allowed messages carry moderation provider/action/category
  attributes for downstream evidence. IM Cloud application message sends
  (`send_message_sync` / `send_message_as_app_sync`) run through the same
  provider/audit boundary and reject blocked cloud/game-room messages before
  sequence allocation; deployments can inject a durable sink with
  `CloudService::with_moderation_audit_sink` and an external provider with
  `CloudService::with_message_moderation`. Do not store moderation labels as a
  second message timeline.

## 6. Reliability And Recovery

- **Idempotent sends**: all message posts and data publishes accept a client
  message id; retries return the original sequence and never duplicate.
- **Ordering**: conversation messages have per-conversation monotonic
  `message_seq`; standard data channels have per-channel monotonic `seq`.
- **Reconnect**: realtime scope sync plus `messages.list` supports bounded
  catch-up; data channels support `data.pull` with `afterSeq` and `data.ack`
  with trimmed-sequence reporting.
- **Client game chat UI**: dedicated `GameChatRail` components are available in
  PC (`@sdkwork/im-pc-chat`), H5 (`@sdkwork/im-h5-chat`), and Flutter
  (`sdkwork_im_flutter_mobile_chat`) packages. They expose localized quick-chat
  buttons and an emote rail with toolbar/button accessibility semantics; hosts
  inject transport callbacks wired to the generated SDK room service, so the UI
  never constructs HTTP clients or credentials. Composers accept the rail as an
  optional slot (`MessageInput`/`ChatWindow` `gameChatRail`, H5 `ChatInputArea`
  /`ChatDetail` `gameChatRail`, Flutter `ChatConversationPage.gameChatRail`) so
  game rooms can mount it without changing ordinary chat surfaces. Example PC
  host wiring:

  ```tsx
  <ChatWindow
    chat={chat}
    gameChatRail={
      <GameChatRail
        quickChatLabel={t('game.quickChat')}
        emoteLabel={t('game.emotes')}
        quickPhrases={localizedPhrases}
        emotes={localizedEmotes}
        onQuickPhrase={(id) => void roomService.postGameQuickChat(roomId, id)}
        onEmote={(id) => void roomService.postGameEmote(roomId, id)}
      />
    }
  />
  ```
  Incoming game `DataPart` messages are recognized on PC/H5/Flutter and rendered
  as quick-chat/emote bubbles with a visual marker (system notices render as a
  centered notice); unknown data parts keep their existing system-message
  behavior. The display text comes from the server-derived summary or the
  host's localized phrase/emote dictionary, never from unescaped HTML.
- **Bounded pulls**: stream `data.pull` windows are capped (192 KiB on
  WebSocket/TCP/QUIC, 48 KiB on UDP); oversized messages are fetched via the
  HTTP message-list path. Conversation history pages cap at the API limit and
  never load unbounded history into memory.
- **Health**: `/healthz` is liveness; `/readyz` fails closed when required
  database/Redis/migration/credential dependencies are unavailable.

## 7. Compliance Checklist For A Game Integration

- [ ] Map match/team rooms to `game` with explicit `maxMembers` and distinct
      `roomId` per match.
- [ ] Map lobby/guild to `chat` and world to sharded `live` rooms.
- [ ] Use `realtime` data channels for frame state, `standard` for reliable
      events, `bulk` for large snapshots; set `allowedProtocols` per channel.
- [ ] Adopt game `DataPart` schemas for moves, quick chat, emotes, and system
      notices; localize quick-chat/emote labels on the client.
- [ ] Send stable `clientMsgId` values for every retried post/publish.
- [ ] Handle `403` / `429` / `data_rate_limited`, reconnect, and bounded catch-up.
- [ ] Configure rate limits and gateway connection capacity for expected peak
      players; shard world channels; load-test with steady-state and >=3x peak.
- [ ] Integrate message recall/mute and customer moderation before launch.
- [ ] Verify tenant/organization isolation and audit evidence in staging.
- [ ] For IM Cloud integrations, provision rooms via `cloudGameRooms.*` and
      admit players through `cloudClient.gameRooms.join` / `leave`; configure
      `SDKWORK_IM_DATA_TRANSFER_SNAPSHOT_PATH` and the cluster bus for
      multi-replica game-state channels.
