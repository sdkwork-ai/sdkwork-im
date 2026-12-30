# IM Cloud Multi-Tenant SDK Integration Guide

Status: active
Owner: `im-platform`
Updated: 2026-12-29
Specs: `SDK_SPEC.md`, `API_SPEC.md`, `SECURITY_SPEC.md`, `MULTI_TENANT_SPEC.md`

This guide defines how applications integrate SDKWork IM in either identity
model without mixing credentials or duplicating transport code.

## 1. Two Identity Modes

| Mode | End-user identity | Credentials | Surface |
| --- | --- | --- | --- |
| SDKWork IAM mode | SDKWork platform user inside an IAM tenant/organization | IAM dual token: `authToken` + `accessToken` (or a token manager/provider exposing both token getters) | `/im/v3/api/chat/**`, presence, social, calls, and IAM-backed realtime transports (WebSocket / TCP / UDP via CCP) |
| IM Cloud application-owned user mode | Customer-owned communication user (`userId` unique inside application + environment); no SDKWork account required | Server side: application server key `imsk_...`; client side: device-bound application user token `imut.<payload>.<signature>` | `/im/v3/api/cloud/**` (server) and `/im/v3/api/cloud/client/**` (app user) |

Rules:

- Never mix `X-API-Key` with IAM/application-user tokens in one client.
  `createSdkworkIamClient` fails fast if an `apiKey` is supplied; cloud facade
  classes validate `imsk_` and `imut.` credential prefixes.
- Server keys (`imsk_...`) must stay on customer backends. Never ship a server
  key in browser, mobile, desktop, or Tauri bundles.
- Application user tokens (`imut.<payload>.<signature>`) are bound to the
  application, environment, user, session, and device. Revoking a
  device/session/user rejects the next request. Disabling or deactivating an
  application user revokes all active sessions in the same transaction, so
  reactivating the profile never resurrects an old token; the client must
  obtain a fresh token. The client sends the token in both
  `Authorization: Bearer` and `Access-Token`; the generated IM cloud client
  handles this pairing.
- Tenant/organization/application/environment scope is resolved by the gateway
  from the verified credential. Clients never send tenant/application selectors.
- `platformUserId` on a cloud application user is an optional correlation to a
  customer/iam identity only; it is not an authentication substitute.

## 2. TypeScript Quick Start

### 2.1 SDKWork IAM mode

```ts
import { createSdkworkIamClient } from '@sdkwork/im-sdk';

const client = createSdkworkIamClient({
  baseUrl: 'https://im.example.com',
  authToken,      // verified SDKWork auth token
  accessToken,    // matching SDKWork access token
  deviceId,
});

const connection = await client.connect({ deviceId });
```

### 2.2 Application-owned user mode (customer backend)

```ts
import { createCloudServerClient } from '@sdkwork/im-sdk';

const server = createCloudServerClient({
  baseUrl: 'https://im.example.com',
  serverKey: process.env.SDKWORK_IM_SERVER_KEY!, // imsk_...
});

// Create/update the customer's communication user.
await server.createUser({
  userId: 'biz-user-42',
  nickname: 'Ada',
  platformUserId: 'crm-user-42',
});

// Update profile; this emits a `user.updated` per-user sync event.
await server.updateUserProfile('biz-user-42', {
  nickname: 'Ada Lovelace',
  tags: ['vip'],
  profile: { department: 'platform' },
});

// Issue a device-bound login token to return to the customer application client.
const token = await server.issueUserToken('biz-user-42', {
  deviceId: 'web-browser-1',
  deviceName: 'Chrome',
  deviceType: 'web',
});
```

### 2.3 Application-owned user mode (client)

```ts
import { createCloudAppUserClient } from '@sdkwork/im-sdk';

const appUser = createCloudAppUserClient({
  baseUrl: 'https://im.example.com',
  appUserToken: token.token, // imut.<payload>.<signature>
});

const me = await appUser.me();

// Pull sync events (bounded page walk) and refresh profile when
// `user.updated` is present anywhere in the fetched pages.
let since = '0';
const sync = await appUser.syncProfile({ since, pageSize: 100, maxPages: 10 });
since = sync.nextEventSeq;
if (sync.profileUpdated) {
  renderProfile(sync.profile);
}
if (sync.hasMore) {
  // Schedule an immediate follow-up with the returned cursor; the walk is bounded.
}

const inbox = await appUser.listConversations({ pageSize: 30 });
const message = await appUser.sendMessage(conversationId, {
  messageType: 'text',
  payload: { text: 'hello' },
  clientMsgId: 'client-msg-1',
});
```

### 2.4 User info update synchronization

1. Customer backend updates the user through
   `PATCH /im/v3/api/cloud/users/{userId}` (`cloudUsers.update`).
2. In the same transaction, IM Cloud appends a per-user sync event
   `user.updated` with payload `{ userId }` for that user.
3. Each connected device pulls events through `cloudClient.sync` /
   `CloudAppUserClient.syncProfile` using its last `event_seq` cursor.
4. When `user.updated` is observed, the client refreshes the authoritative
   profile through `cloudClient.me` / `appUser.me()` and updates local UI/cache.
5. Status changes (`disabled`/`deactivated`) also emit `user.updated`; token
   verification fails closed immediately on the next request.

## 3. Multi-Language SDK Coverage

All official OpenAPI-generated transports contain the IM Cloud operations and
models from the same authority OpenAPI (`apis/open-api/im/sdkwork-im-im.openapi.yaml`):

| Language | Generated cloud transport | Authored realtime/facade |
| --- | --- | --- |
| TypeScript | `sdkwork-im-sdk-typescript/generated/server-openapi` | `@sdkwork/im-sdk` (`ImSdkClient`, `CloudServerClient`, `CloudAppUserClient`, CCP WebSocket/TCP/UDP transports) |
| Flutter | `im_sdk_generated` | `im_sdk_composed` CCP WebSocket client |
| Rust / Java / Kotlin / C# / Swift / Go / Python | Generated `server-openapi` transport with cloud API and DTOs | Generated HTTP transport (no separate cloud facade required; inject base URL and credential headers/token provider) |

Every generated transport is generator-owned. Do not edit generated files;
change the OpenAPI authority or authored facade source and regenerate through
the family `generate-sdk.mjs` entrypoint.

`node sdks/test/cloud-sdk-parity.test.mjs` verifies that all nine generated
language workspaces carry cloud API/model output and that the authority
OpenAPI defines the required cloud operations.

## 4. Realtime Protocols

- SDKWork IAM mode: `ImSdkClient` supports WebSocket (`/im/v3/api/realtime/ws`,
  CCP subprotocol `sdkwork-im.ccp.ws.v1`), TCP, and UDP CCP transports with
  automatic fallback policy, heartbeat, checkpoint, and catch-up.
- IM Cloud application-owned user mode in this release uses HTTP sync events
  (`cloudClient.sync`) for multi-device catch-up; the cloud server/client APIs
  are HTTP/JSON with the standard response envelope and RFC 9457 errors.
- Browser WebSocket authentication never places tokens in URL query parameters
  or subprotocol names; tokens travel in the authenticated `auth.init` frame
  for IAM-backed browser connections or trusted host headers for injected
  transports.
