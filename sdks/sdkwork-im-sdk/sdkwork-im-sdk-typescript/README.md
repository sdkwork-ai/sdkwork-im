# @sdkwork/im-sdk

Layered TypeScript SDK for Sdkwork IM IM runtime APIs.

This package exposes the app-facing `ImSdkClient` facade. Generated HTTP
transport is consumed through the local `generated/server-openapi` boundary, whose generated
transport id is `sdkwork-im-sdk-generated-typescript`; applications import only `@sdkwork/im-sdk`.
Realtime websocket behavior and semantic convenience modules live in `src/`.

## Identity Modes

The package supports two credential models without mixing them:

- **SDKWork IAM mode**: `createSdkworkIamClient({ baseUrl, authToken, accessToken })`
  uses the verified IAM dual-token pair for `/im/v3/api/chat/**` and the
  IAM-backed realtime transports. `ImSdkClient` also exposes the generated
  `cloud` API namespace.
- **IM Cloud application-owned users**: `CloudServerClient` uses an
  application server key (`imsk_...`) for server-side user/token/message/usage
  management; `CloudAppUserClient` uses an application user token
  (`imut.<payload>.<signature>`) in both `Authorization` and `Access-Token` for
  client messaging, sync, and device/session management. No SDKWork account is
  required for end users. Disabling/deactivating a user revokes active
  sessions immediately; reactivating requires a fresh token.

`CloudServerClient.updateUserProfile(...)` emits a `user.updated` per-user sync
event; `CloudAppUserClient.syncProfile({ since })` pulls sync events, detects
that event, and refreshes the authoritative profile through `me.retrieve()`.
See `docs/guides/im-cloud-sdk-integration.md` for full examples, and
`node --test sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/tests/cloud-module.test.mjs`
for the contract test.

## Game Rooms And In-Cloud Game Rooms

`ImSdkClient.rooms` exposes room lifecycle and room-scoped messages, including
quick-chat/emote/system-notice/move DataPart helpers:

```ts
const client = createSdkworkIamClient({ baseUrl, authToken, accessToken });
await client.rooms.create({ roomId: 'match-42', roomKind: 'game', maxMembers: 4 });
await client.rooms.enter('match-42');
await client.rooms.postGameQuickChat('match-42', 'attack_mid', { locale: 'en-US' });
await client.rooms.postGameEmote('match-42', 'gg');
await client.rooms.postGameSystemNotice('match-42', 'Match starting');
const page = await client.rooms.list({ pageSize: 20 });
const history = await client.rooms.messages.list('match-42', { pageSize: 20 });
await client.rooms.update('match-42', { maxMembers: 2 });
await client.rooms.dissolve('match-42');
```

IM Cloud credentials use `CloudServerClient.createGameRoom/listGameRooms/
retrieveGameRoom/updateGameRoom/dissolveGameRoom` and
`CloudAppUserClient.listGameRooms/joinGameRoom/leaveGameRoom`; room chat uses
`CloudAppUserClient.sendMessage(room.conversationId, ...)`.

## Realtime Websocket

`ImSdkClient.connect()` opens `/im/v3/api/realtime/ws` through the authored
websocket adapter. The adapter preserves deployment base paths, for example
`wss://chat.example.com/sdkwork/chat` becomes
`wss://chat.example.com/sdkwork/chat/im/v3/api/realtime/ws`.

Browser runtimes use `globalThis.WebSocket`. Browser websocket APIs cannot set
custom request headers, so authenticated browser connections send the current
dual-token session in the first `auth.init` frame. The gateway validates that
frame through appbase current-session, projects trusted AppContext headers to
session-gateway, responds with `auth.ok`, and only then does the SDK send
subscription frames.

The handshake URL never carries auth tokens or conversation subscriptions. A
browser connection starts with:

```json
{
  "type": "auth.init",
  "authToken": "<auth-token>",
  "accessToken": "<access-token>",
  "deviceId": "<device-id>"
}
```

The server responds with `auth.ok` or `error` carrying a server-generated
`traceId`; clients do not send `requestId` or client-created trace identifiers
for realtime correlation. After `auth.ok`, the SDK completes the CCP control
handshake (`hello` → `hello_ack` → `auth_bind` → `auth_ok`) and only then enters
lifecycle `open` and sends `subscriptions.sync` frames as CCP `kind: cmd`
business envelopes. `conversationId` values must not be appended to the
websocket URL.

Node, Tauri, tests, and other host runtimes can inject a transport:

```ts
import { ImSdkClient, type ImWebSocketFactory } from '@sdkwork/im-sdk';

const webSocketFactory: ImWebSocketFactory = (url, options) => {
  return new NodeWebSocket(url, options.protocols, {
    headers: options.headers,
  });
};

const client = new ImSdkClient({
  authToken,
  accessToken,
  headerProvider: () => ({
    'X-Sdkwork-Tenant-Id': tenantId,
    'X-Sdkwork-User-Id': userId,
    'X-Sdkwork-Device-Id': deviceId,
  }),
  webSocketFactory,
  websocketBaseUrl: 'wss://chat.example.com/sdkwork/chat',
});

const connection = await client.connect({
  connectionTimeoutMs: 15_000,
  deviceId,
  heartbeat: {
    intervalMs: 30_000,
    timeoutMs: 75_000,
  },
  subscriptions: {
    conversations: [conversationId],
  },
});

connection.messages.onConversation(conversationId, async (message, context) => {
  await context.ack();
});

connection.subscriptions.syncConversations([
  conversationId,
  anotherConversationId,
]);
```

The wire mode is CCP JSON over WebSocket subprotocol `sdkwork-im.ccp.ws.v1`:

- Browser mode sends `auth.init` first, waits for `auth.ok`, completes the CCP handshake, and only then reports lifecycle `open`.
- Node/Tauri injected websocket factories may forward `Authorization`, `Access-Token`, and AppContext headers for trusted host runtimes and skip `auth.init`.
- `subscriptions.sync` is deferred until the CCP `ready` phase. Calling `connection.subscriptions.syncConversations(...)` before `open` only marks a dirty snapshot; the SDK flushes it after `auth_ok`.
- A connection that never reaches the native websocket `open` event emits `websocket_connect_timeout` and queues a close for the first safe moment. Application connection managers should treat this as a reconnectable transport error.
- Heartbeats are enabled by default. The SDK sends `ping` frames and treats any inbound frame as liveness; if the socket stays silent past `timeoutMs`, it emits `websocket_heartbeat_timeout` and closes the connection so the app-level connection manager can reconnect. Pass `heartbeat: false` only for tests or runtimes with their own equivalent liveness checks.
- Server `error` control frames are surfaced through `connection.lifecycle.onError(...)`. Fatal websocket auth, session, token, upstream, and connect errors also move the connection into `error` state and close the socket; non-fatal subscription or business errors leave the socket open.
- `event.window` frames are decoded into `messages.onConversation(...)` callbacks.
- `context.ack()` sends `events.ack` with the received realtime sequence.
- Auth tokens are not sent as websocket URL query parameters or subprotocol names.

Do not hand-edit `generated/server-openapi`. Update the OpenAPI authority or
authored facade source, then run:

```bash
node ../bin/generate-sdk.mjs --language typescript
```

## Release Snapshot Boundary

This workspace inherits the current SDK release snapshot from
`artifacts/releases/wave-d-2026-04-08/sdk-release-catalog.json`.

- `state = template_only_pending_generation`
- `generationStatus = generated`
- `releaseStatus = not_published`
- `plannedVersion = null`
- `versionStatus = version_unassigned_pending_freeze`
- `versionDecisionSourcePath = null`

The release catalog remains the machine-readable source of truth:
`sdk-release-catalog.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=b08bd1f82059e9504f7f644710ce806b3511d6b247c6afa99f9fec66dabf81c2 template=1 -->
## sdkwork-im-sdk — TypeScript

> Generated by `sdkwork-specs/tools/sync-sdk-docs.mjs` from `sdk-manifest.json` and the generated language package. Do not edit by hand.

### Package

| Fact | Value |
| --- | --- |
| SDK family | `sdkwork-im-sdk` |
| Language | TypeScript (`typescript`) |
| Consumer package | `@sdkwork/im-sdk` |
| Transport package | `sdkwork-im-sdk-generated-typescript` |
| Workspace | `sdkwork-im-sdk-typescript` |
| Generated output | `sdkwork-im-sdk-typescript/generated/server-openapi` |
| Materialization | materialized |
| API authority | `sdkwork-im.im` |
| API prefix | `/im/v3/api` |
| Auth modes | anonymous, api-key-or-dual-token |

### Install

```bash
npm install @sdkwork/im-sdk
```

### Quick Start

Excerpt from the generated package README (`sdkwork-im-sdk-typescript/generated/server-openapi/README.md`):

```typescript
import { SdkworkImClient } from '@sdkwork/im-sdk';

const client = new SdkworkImClient({
  baseUrl: 'http://127.0.0.1:18089',
  timeout: 30000,
});

// Mode A: API Key (recommended for server-to-server calls)
client.setApiKey('your-api-key');

// Use the SDK
const result = await client.cloud.cloudClient.me.retrieve();
```

### Authentication

Declared auth modes: anonymous, api-key-or-dual-token.

- Credentials are bound once at bootstrap through the generated token manager hook or credential provider; never pass raw auth headers per call.
- Tenant/organization context is derived by the server from verified tokens; do not send tenant selector parameters.
- Errors follow the SDKWork `ProblemDetail` shape (`code`, `traceId`, optional `i18nKey`/`locale`).

### Agent And Machine Entrypoints

- Family agent guide: [AGENTS.md](../AGENTS.md)
- Capability index: [sdk-capabilities.json](../sdk-capabilities.json)
- Integration skill: [im-sdk-integration/SKILL.md](../skills/im-sdk-integration/SKILL.md)
- Generated package README: `sdkwork-im-sdk-typescript/generated/server-openapi/README.md`

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
