# IM Data Transfer Contract

Status: active
Owner: `im-platform`
Surface: `/im/v3/api/data/*`, CCP data business commands (`cc.data.*`), UDP data datagrams
Component authority: `crates/sdkwork-im-data-transfer/specs/component.spec.json`

## 1. Purpose

Sdkwork IM owns a generic, tiered data transfer plane for realtime application state,
game synchronization, device telemetry, and low-priority bulk payloads. It is an IM
capability and shares authentication, tenant/organization isolation, transport links,
and SDK generation with the rest of IM.

## 2. Delivery Tiers

| Tier | Semantics | Default protocol | Default TTL | Default payload limit | Default retention |
| --- | --- | --- | --- | --- | --- |
| `realtime` | Best-effort, low latency, drop-oldest per link, no mandatory ACK | `udp` | 5 s | 32 KiB | 256 messages |
| `standard` | Reliable ordered, retention, ACK cursor, pull recovery | `tcp` | 1 h | 1 MiB | 2,000 messages |
| `bulk` | Low-priority store-and-forward, isolated link lane, larger payloads | `tcp` | 24 h | 4 MiB | 2,000 messages |

- `http` is rejected for `realtime`.
- Channel policy declares `allowedProtocols`; `data` publish requests are validated
  against the channel protocol list and tier compatibility.
- Each link has isolated bounded lanes: `realtime` (drop-oldest), `standard`
  (drop-newest), `bulk` (drop-newest). A bulk burst cannot evict or starve realtime
  frames. Consumers drain realtime first, then standard, then bulk.

## 3. Channel Model

| Mode | Membership | Publish authorization |
| --- | --- | --- |
| `direct` | Fixed pair of principals; idempotent canonical key per tenant/organization | Either member |
| `group` | Owner-managed member set, bounded by `maxMembers` | Owner, publisher, member |
| `broadcast` | Owner plus subscribers who may self-join as `subscriber` | Owner or publisher only |

- Every operation is bound to the verified caller tenant and organization.
- Cross-tenant and cross-organization identifiers resolve as `data_channel_not_found`.
- Non-member access fails with `data_channel_access_denied` (`403`).
- Role management: the owner role is immutable through member APIs and can never be
  removed or demoted. Only the owner may grant or modify the `publisher` role.
  Publishers may add, adjust, or remove `member`/`subscriber` entries, but cannot
  alter or remove the owner or peer publishers. Owners may manage any non-owner
  member.
- Channel creation supports idempotent direct lookup, serialized per canonical direct
  key so concurrent creates from either peer converge on one channel; acknowledgement
  cursors are monotonic and clamped to the latest channel sequence.
- Node-wide channel capacity is reserved atomically; concurrent creates across
  tenants cannot exceed `SDKWORK_IM_DATA_MAX_TOTAL_CHANNELS`.
- Publishing is idempotent per `(senderPrincipalId, clientMessageId)` within retained
  message history.
- Payload sizes are bounded by tier, channel, and node caps (`413` when exceeded).
- Each channel retains a bounded log; trimming advances `trimmedThroughSeq`.

## 4. HTTP Contract

Authority: `apis/open-api/im/sdkwork-im-im.openapi.yaml` (`data` tag).

| Method | Path | operationId | Success |
| --- | --- | --- | --- |
| GET | `/im/v3/api/data/channels` | `data.channels.list` | `200` cursor page |
| POST | `/im/v3/api/data/channels` | `data.channels.create` | `201` item |
| GET | `/im/v3/api/data/channels/{channelId}` | `data.channels.retrieve` | `200` item |
| PATCH | `/im/v3/api/data/channels/{channelId}` | `data.channels.update` | `200` item |
| DELETE | `/im/v3/api/data/channels/{channelId}` | `data.channels.delete` | `204` |
| GET | `/im/v3/api/data/channels/{channelId}/members` | `data.channels.members.list` | `200` page |
| POST | `/im/v3/api/data/channels/{channelId}/members` | `data.channels.members.create` | `201` item |
| DELETE | `/im/v3/api/data/channels/{channelId}/members/{principalId}` | `data.channels.members.delete` | `204` |
| GET | `/im/v3/api/data/channels/{channelId}/messages` | `data.channels.messages.list` | `200` cursor page |
| POST | `/im/v3/api/data/channels/{channelId}/messages` | `data.channels.messages.create` | `201` item |
| POST | `/im/v3/api/data/channels/{channelId}/ack` | `data.channels.ack` | `200` item |
| GET | `/im/v3/api/data/stats` | `data.stats.retrieve` | `200` item |

All JSON responses use the SDKWork response envelope. All `u64`/`int64` wire fields
(`ttlMs`, `maxPayloadBytes`, `createdAtMs`, `updatedAtMs`, `seq`, `payloadBytes`,
`checksum`, counters) are decimal strings and generated SDKs preserve them as strings.
Payloads are base64-encoded strings so arbitrary binary data is supported.
List endpoints use opaque cursor pagination with `page_size` (default 20, maximum
200). Channel members are ordered by role rank (owner, publisher, member, subscriber)
then principal id, and the cursor is stable across pages.

## 5. CCP And UDP Wire Contract

Business schemas:

| Direction | Kind | Schema | Payload `type` |
| --- | --- | --- | --- |
| Client -> server | `cmd` | `cc.data.subscribe.v1` | `data.subscribe` |
| Client -> server | `cmd` | `cc.data.publish.v1` | `data.publish` |
| Client -> server | `cmd` | `cc.data.publish.chunk.v1` | `data.publish.chunk` |
| Client -> server | `cmd` | `cc.data.pull.v1` | `data.pull` |
| Client -> server | `ack` | `cc.data.ack.v1` | `data.ack` |
| Server -> client | `evt` | `cc.data.subscribed.v1` | `data.subscribed` |
| Server -> client | `evt` | `cc.data.published.v1` | `data.published` |
| Server -> client | `evt` | `cc.data.publish.chunk_ack.v1` | `data.publish.chunk_ack` |
| Server -> client | `evt` | `cc.data.frame.v1` | `data.frame` |
| Server -> client | `evt` | `cc.data.window.v1` | `data.window` |
| Server -> client | `evt` | `cc.data.fragment.v1` | `data.fragment` |
| Server -> client | `ack` | `cc.data.acked.v1` | `data.acked` |
| Server -> client | `error` | `cc.data.error.v1` | `error` |

- Stream links (WebSocket, TCP, QUIC) reuse the authenticated CCP session and push
  `data.frame` frames to subscribed links. When a message payload exceeds 128 KiB,
  stream pushes use `data.fragment` frames (128 KiB raw chunks) so they stay below
  WebSocket frame/message and TCP/QUIC framing limits; clients reassemble them with
  the same checksum-validated fragment flow as UDP.
- The HTTP publish route uses a route-scoped body limit derived from the runtime's
  maximum payload cap (`base64(maxPayloadCap) + 64 KiB`), so configured bulk payloads
  up to 4 MiB are accepted even though other routes retain the gateway-wide body limit.
- UDP uses the existing `ccp/udp/1` CCP envelope. After full IAM dual-token
  verification in `auth_bind`, the server returns `udp_session_token` and
  `udp_session_ttl_secs` in `auth_ok`; subsequent UDP data datagrams include
  `dataSessionToken`. The token is bound to the authenticated source `SocketAddr`;
  datagrams from a different address are rejected with `data_request_invalid` and
  the client must re-run `auth_bind` (which refreshes the bound address).
- Chunked client publishes: payloads larger than 32 KiB may be sent as
  `data.publish.chunk` frames with a stable `uploadId`, repeated publish metadata,
  `chunkIndex`/`chunkCount`, `totalBytes`, and FNV-1a `checksum`. Each link keeps a
  bounded per-link reassembler (16 uploads, 128 KiB max chunk, 30 s expiry) and
  returns `data.publish.chunk_ack` per accepted non-final chunk, then the normal
  `data.published` response once the final chunk completes and checksum matches.
  Chunked completion responses are compact: `payloadOmitted` is `true`, the echoed
  `message.payload` is empty, and `payloadBytes`/`checksum` and all metadata remain
  intact so the response fits UDP datagrams and stream frame limits. Direct
  `data.publish` responses keep the echoed payload. Inconsistent metadata,
  duplicate conflicting chunks, and checksum mismatches are rejected with
  `data_fragment_invalid`.
- UDP pushes are fragmented at `SDKWORK_IM_DATA_UDP_FRAGMENT_PAYLOAD_BYTES` with
  message metadata, fragment index/count, total bytes, and FNV-1a checksum.
- Fragment reassembly is bounded by pending message count, byte budget, per-fragment
  size, and timeout; corruption, conflicting metadata, and oversized assemblies are
  rejected with `data_fragment_invalid`.

## 6. Reliability, Backpressure, And Security

- Per-principal token buckets enforce `publish_rate_per_second` and `publish_burst`;
  rate-limited requests fail with `data_rate_limited` and `retryAfterMs` (CCP) or
  `429` (HTTP).
- `realtime` overflow evicts the oldest queued frame and increments
  `total_realtime_dropped`; `standard`/`bulk` overflow drops the incoming frame and
  increments `total_backpressure_dropped`.
- Publish fanout uses a per-channel subscriber index: each subscribed link is
  registered once in the channel's subscriber map and publish iterates only that
  channel's subscribers (`O(subscribers)`) instead of scanning all links on the
  node. Closed links are removed lazily or on unregister, so long-lived game
  gateway processes do not retain dead subscriber state.
- Per-principal rate-limit buckets are keyed by tenant, organization, and
  principal so identical principal ids in different organizations never share a
  quota.
- Delivered messages remain recoverable through cursor pull and ACK while retained.
- Channel TTL expiry hides expired messages from pull and advances the pull cursor.
- Pull `page_size`/`limit` defaults to 20 and is bounded to `1..=200` in both HTTP
  and CCP paths. CCP `data.pull` windows are additionally bounded by an estimated
  192 KiB JSON/base64 wire budget on WebSocket/TCP/QUIC and 48 KiB on UDP datagrams,
  so frames stay below each transport limit; the page ends early with `hasMore=true`
  and a correct next cursor. If a
  single message exceeds that stream budget, the CCP pull returns
  `data_payload_too_large` and the client must fetch it through the HTTP messages
  list path (which is only bounded by page size).
- `GET /im/v3/api/data/stats` is scoped to the verified caller: channel and pending
  counts cover channels the caller is a member of, active links cover the caller's
  own links, and cumulative counters cover actions performed by the caller.
  Cross-tenant, cross-organization, and other principals' activity is never included.
- Every channel read/write validates tenant, organization, membership, and role.
- Identifier and fanout bounds: IDs are 1..=128 bytes without control characters,
  principal kinds are 1..=64 bytes, `excludeDeviceId` is 1..=128 bytes, and a link
  may subscribe to at most 1,024 channels per `data.subscribe`.
- Bearer tokens are never echoed in data payloads or logs; UDP session tokens are
  opaque random values with bounded TTL.

## 7. SDK Surface

- Nine generated transport SDKs expose the 12 HTTP operations via a `data` API
  family.
- The TypeScript composed SDK exposes `client.data` for channel/member/message
  management (including `publishBytes` and `publishJson`) and `client.connect().data`
  for live CCP data commands (including `publishJson`), binary payload encoding, UDP
  token propagation, fragment reassembly, and event subscriptions (`onFrame`,
  `onPublished`, `onWindow`, `onAcked`, `onSubscribed`, `onError`).
- Live stream `publish()` accepts up to 8 MiB raw payloads. Payloads above 32 KiB
  are automatically split into 32 KiB `data.publish.chunk` frames so they fit UDP
  datagrams and WebSocket/TCP/QUIC frame budgets; payloads above 8 MiB must use the
  HTTP data module `publishBytes` path.

## 8. Game Transfer Profiles And Uniform Envelope

The server runtime stays game-agnostic. Games declare a transfer profile on
the generic channel via reserved `metadata` entries, validated on create and
update:

| Metadata key | Rule |
| --- | --- |
| `sdkwork.game.key` | 1..=64 bytes, lowercase `[a-z0-9][a-z0-9._-]*` starting with a letter or digit |
| `sdkwork.data.scenario` | One of `realtime-state`, `reliable-event`, `bulk-snapshot`, `broadcast-announcement` |
| `sdkwork.data.schema` | 1..=128 bytes, same token character class |
| `sdkwork.data.schemaVersion` | Positive base-10 integer |

Scenario policy validation on the effective channel mode, delivery class, and
protocol list:

- `realtime-state`: delivery class `realtime`, and `http` is not allowed.
- `reliable-event`: delivery class `standard`.
- `bulk-snapshot`: delivery class `bulk`.
- `broadcast-announcement`: mode `broadcast` and delivery class `standard`.

Other metadata keys are game-owned opaque strings within the existing metadata
limits; the server never branches on game keys or payload contents. Update
validation uses the next effective tier/protocols/mode so a profile cannot be
mutated into an inconsistent policy. Unknown scenarios, invalid tokens, and
scenario/tier/mode mismatches fail with `data_request_invalid` (`400`).

The uniform JSON game data envelope used by SDK profile helpers and demos is:

```json
{
  "schema": "game.chess.move.v1",
  "schemaVersion": 1,
  "gameKey": "chess",
  "sentAtMs": "1735800000000",
  "payload": { "from": "e2", "to": "e4" }
}
```

`sentAtMs` and all 64-bit numeric fields are decimal strings; `payload` is
opaque game data. The TypeScript and Flutter composed SDKs expose profile
resolution, channel request mapping, envelope build/parse helpers, and game
channel publish helpers (`createGameChannel`/`publishGameJson` in TypeScript);
the other language demos implement the same profile and envelope constants over
their generated HTTP data APIs. Detailed application scenarios and per-language
demo paths live in `docs/guides/integrator/im-data-transfer-game-scenarios.md`.

## 9. Configuration

Environment variables (all optional, conservative defaults):

- `SDKWORK_IM_DATA_MAX_CHANNELS_PER_TENANT`
- `SDKWORK_IM_DATA_MAX_TOTAL_CHANNELS`
- `SDKWORK_IM_DATA_MAX_PAYLOAD_BYTES_REALTIME|STANDARD|BULK`
- `SDKWORK_IM_DATA_TTL_MS_REALTIME|STANDARD|BULK`
- `SDKWORK_IM_DATA_RETAINED_REALTIME|STANDARD|BULK`
- `SDKWORK_IM_DATA_MAX_MEMBERS_DIRECT|GROUP|BROADCAST`
- `SDKWORK_IM_DATA_PUBLISH_RATE_PER_SECOND`
- `SDKWORK_IM_DATA_PUBLISH_BURST`
- `SDKWORK_IM_DATA_LINK_QUEUE_CAPACITY`
- `SDKWORK_IM_DATA_UDP_FRAGMENT_PAYLOAD_BYTES`
- `SDKWORK_IM_DATA_MAX_RATE_LIMIT_BUCKETS` (default 50,000)
- `SDKWORK_IM_DATA_MAX_METRIC_SCOPES` (default 50,000)
- `SDKWORK_IM_REALTIME_UDP_DATA_SESSION_TTL_SECS`

Per-principal rate-limit buckets and cumulative metric scopes are bounded maps: when
a map reaches its configured cap, the least-recently-used entries are evicted in
batches so long-lived gateways do not accumulate unbounded per-principal state.

## 10. Persistence Boundary

The runtime keeps channel state, retained messages, ACK cursors, and active links in
process memory for the current standalone gateway. Durable PostgreSQL channel
persistence requires a reviewed schema migration under `database/` before enabling
cross-restart or multi-node channel authority; until then clients use cursor pull
and ACK semantics within the retained window.
