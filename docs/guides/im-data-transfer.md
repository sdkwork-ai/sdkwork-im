# IM Data Transfer Developer Guide

This guide explains how to use the Sdkwork IM tiered data transfer capability for
low-latency game state synchronization, reliable application data, and bulk payload
delivery.

For third-party application onboarding across all nine SDK languages, published
package names, language-specific quickstarts, scenario recipes, and error/retry
guidance, see the
[IM Data Transfer SDK Integration Guide](integrator/im-data-transfer-sdk-integration.md).
For game application scenarios, game-defined transfer profiles, the uniform game
data envelope, and complete per-language demos, see the
[IM Data Transfer Game Scenarios Guide](integrator/im-data-transfer-game-scenarios.md).

## Delivery Tiers

| Tier | Use when | Protocol hint | Delivery behavior |
| --- | --- | --- | --- |
| `realtime` | Player position, input, presence, fast-changing state | `udp` | Best-effort, low latency, drop-oldest per link queue |
| `standard` | Match events, game actions, reliable state changes | `tcp` or `websocket` | Reliable, retained, pull + ACK recovery |
| `bulk` | Large snapshots, logs, background assets | `tcp` or `http` | Low priority, flow-controlled, isolated from realtime |

Realtime frames are delivered ahead of standard and bulk frames. A bulk burst never
evicts realtime frames because each link has separate bounded realtime, standard, and
bulk lanes.

## Channel Modes

- `direct`: one-to-one channel between two principals. Creating the same pair twice
  returns the existing channel.
- `group`: owner-managed membership with owner, publisher, member, and subscriber
  roles. Any member can publish. The owner role cannot be changed or removed; only
  the owner can grant `publisher`, and publishers manage only `member`/`subscriber`.
- `broadcast`: subscribers self-join; only owner/publisher roles can publish.

Member listing is cursor paginated (`page_size` default 20, maximum 200) and ordered
by role rank (owner, publisher, member, subscriber) then principal id.

## HTTP Quick Start

```bash
BASE=http://127.0.0.1:28080
# All protected endpoints require the standard IM dual-token headers.

# Create a direct realtime channel to peer user 2
curl -X POST "$BASE/im/v3/api/data/channels" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $AUTH_TOKEN" \
  -H "Access-Token: $ACCESS_TOKEN" \
  -d '{
    "mode": "direct",
    "directPeerPrincipalId": "2",
    "deliveryClass": "realtime",
    "allowedProtocols": ["udp", "tcp"],
    "ttlMs": "15000"
  }'

# Publish a binary payload (base64)
curl -X POST "$BASE/im/v3/api/data/channels/$CHANNEL_ID/messages" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $AUTH_TOKEN" \
  -H "Access-Token: $ACCESS_TOKEN" \
  -d '{"clientMessageId":"move-1","deliveryClass":"realtime","protocol":"udp","payload":"cG9zaXRpb246MTIsMjA="}'

# Pull retained messages after a cursor, then ACK
curl "$BASE/im/v3/api/data/channels/$CHANNEL_ID/messages?page_size=50" \
  -H "Authorization: Bearer $AUTH_TOKEN" -H "Access-Token: $ACCESS_TOKEN"
curl -X POST "$BASE/im/v3/api/data/channels/$CHANNEL_ID/ack" \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $AUTH_TOKEN" -H "Access-Token: $ACCESS_TOKEN" \
  -d '{"ackedSeq":"1"}'
```

All int64 fields (`seq`, `ackedSeq`, `ttlMs`, `maxPayloadBytes`, timestamps, checksums,
and stats counters) are transmitted as decimal strings.

## TypeScript SDK

```ts
import { ImSdkClient } from '@sdkwork/im-sdk';

const sdk = new ImSdkClient({
  apiBaseUrl: 'https://im.example.com',
  authToken: process.env.IM_AUTH_TOKEN,
  accessToken: process.env.IM_ACCESS_TOKEN,
});

// Channel management
const channel = await sdk.data.createGroupChannel('match-room-1', {
  deliveryClass: 'standard',
  allowedProtocols: ['tcp', 'websocket', 'udp'],
});
await sdk.data.addMember(channel.channelId, { principalId: 'player-2', role: 'member' });

// Publish bytes or JSON over HTTP
const result = await sdk.data.publishBytes(channel.channelId, new Uint8Array([1, 2, 3]), {
  deliveryClass: 'standard',
  protocol: 'tcp',
});
await sdk.data.publishJson(channel.channelId, { x: 10, y: 20 }, {
  deliveryClass: 'standard',
  protocol: 'tcp',
});

// Live connection over WebSocket/TCP/UDP with automatic fragment reassembly
const live = await sdk.connect({
  transport: 'websocket', // or 'tcp' / 'udp' on Node runtimes
  deviceId: 'device-1',
});
live.data.onFrame(({ message }) => {
  console.log('seq', message.seq, 'bytes', message.payloadBytes);
});
live.data.subscribe([channel.channelId]);
const clientMessageId = live.data.publish(
  channel.channelId,
  new Uint8Array([10, 20, 30]),
  { deliveryClass: 'realtime', protocol: 'udp', ttlMs: 5000 },
);
live.data.publishJson(
  channel.channelId,
  { x: 10, y: 20, tick: 42 },
  { deliveryClass: 'realtime', protocol: 'udp', ttlMs: 5000 },
);
live.data.pull(channel.channelId, '0', 100);
live.data.ack(channel.channelId, '1');
```

UDP sessions automatically receive a short-lived `udp_session_token` from the CCP
`auth_ok` frame; the token is bound to the authenticated source address and must be
refreshed through `auth_bind` if the client socket address changes. The composed SDK
includes the token on subsequent UDP data commands and reassembles `data.fragment`
frames. CCP `data.pull` windows are capped to keep stream frames within transport
limits (192 KiB estimated budget on WebSocket/TCP/QUIC, 48 KiB on UDP); if a single
message is too large for the stream window, the server returns
`data_payload_too_large` and the client should use HTTP `listMessages` for that pull.
Chunked publish completion responses are compact (`payloadOmitted: true`, empty
`message.payload`, intact `payloadBytes` and `checksum`) so large publishes work
across UDP and stream transports without oversized acknowledgements. Server pushes larger than 128 KiB are fragmented
over WebSocket/TCP/QUIC as well, so a single large bulk message never breaks a
subscribed stream link. Live `live.data.publish()` accepts up to 8 MiB raw payloads
and automatically splits payloads above 32 KiB into `data.publish.chunk` frames,
so the same call works across WebSocket, TCP, QUIC, and UDP datagrams. Payloads above
8 MiB must use the HTTP `publishBytes` path (the HTTP publish route accepts up to the
configured bulk payload cap).

## Flutter SDK

Flutter's generated `SdkworkImClient` exposes the HTTP `data` API
(`client.data.channelsCreate`, `channelsMembersCreate`, `channelsMessagesCreate`,
`channelsMessagesList`, `channelsAck`, `statsRetrieve`, ...). The composed
`ImSdkComposedClient.connect()` connection exposes the live stream as
`ImLiveConnection.data` with `subscribe`, `publish` (auto-chunked above 32 KiB),
`publishJson`, `pull`, `ack`, and `onFrame` / `onPublished` / `onWindow` / `onAcked` /
`onSubscribed` / `onError` callbacks, including UDP `dataSessionToken` propagation and
`data.fragment` reassembly with checksum validation. The Flutter IM mobile application
demo tab (`ImFlutterDataTransferDemoService`) exercises all eight capabilities end to
end against the injected core SDK bundle in non-production environments.

## Game-Defined Transfer Profiles

Games customize data transfer by declaring a profile (`gameKey`, `scenario`,
`schema`, `schemaVersion`, optional limits/protocols, and game-owned `metadata`)
instead of adding server branches. The profile maps onto reserved channel
metadata keys (`sdkwork.game.key`, `sdkwork.data.scenario`,
`sdkwork.data.schema`, `sdkwork.data.schemaVersion`) enforced generically by the
server on create and update:

- `realtime-state`: `realtime` tier, `http` disallowed (positions, input ticks).
- `reliable-event`: `standard` tier (moves, match actions, durable events).
- `bulk-snapshot`: `bulk` tier (replays, world snapshots, large manifests).
- `broadcast-announcement`: `broadcast` mode + `standard` tier (arena/season
  notices to self-joined subscribers).

Game payloads share one JSON envelope across every SDK language and transport:

```json
{
  "schema": "game.chess.move.v1",
  "schemaVersion": 1,
  "gameKey": "chess",
  "sentAtMs": "1735800000000",
  "payload": { "from": "e2", "to": "e4" }
}
```

The TypeScript composed SDK exposes `client.data.createGameChannel`,
`publishGameJson`, and profile/envelope helpers; Flutter exposes the equivalent
helpers on `im_sdk_composed`. Every language workspace ships a complete demo
under `sdkwork-im-sdk-<language>/demo/` implementing the same profile and
envelope contract over its generated data API. See the
[Game Scenarios Guide](integrator/im-data-transfer-game-scenarios.md) for the
full scenario catalog, server/client flow, and per-language demo commands.

## Error Codes

| Code | HTTP | Meaning |
| --- | --- | --- |
| `data_channel_not_found` | 404 | Channel absent or outside caller tenant/organization |
| `data_channel_access_denied` | 403 | Caller lacks channel role or membership |
| `data_channel_mode_invalid` | 400 | Operation not supported by direct/group/broadcast mode |
| `data_request_invalid` | 400 | Invalid payload, protocol, tier, or cursor |
| `data_payload_too_large` | 413 | Payload exceeds tier or channel limit |
| `data_rate_limited` | 429 | Publish rate exceeded, retry later |
| `data_capacity_exceeded` | 503 | Tenant/node/member channel capacity reached |
| `data_fragment_invalid` | 400 | Malformed/rejected fragment reassembly |

## Operational Statistics

Per-principal rate-limit buckets and cumulative metric scopes are bounded maps
(`SDKWORK_IM_DATA_MAX_RATE_LIMIT_BUCKETS` and `SDKWORK_IM_DATA_MAX_METRIC_SCOPES`,
default 50,000 each); least-recently-used entries are evicted in batches under
budget pressure.

`GET /im/v3/api/data/stats` returns channel and active link counts plus published,
message byte, delivered, realtime dropped, backpressure dropped, rate limited,
duplicate, trimmed, and pending message counters. Statistics are scoped to the
verified caller: channels are limited to the caller's memberships, links to the
caller's own links, and cumulative counters to the caller's own actions. Use
`total_realtime_dropped` to monitor best-effort realtime shedding and
`total_backpressure_dropped` for reliable tier pressure.
