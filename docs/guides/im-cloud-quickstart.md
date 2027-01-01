# IM Cloud Quickstart

Status: active
Owner: `im-platform`
Audience: developers integrating a customer application with SDKWORK IM Cloud
References: [ADR-20261217](../architecture/decisions/ADR-20261217-im-cloud-application-scope.md),
[REQ-2026-1217](../product/requirements/REQ-2026-1217-im-cloud-multi-tenant.md)

## 1. Scope Model

```text
SDKWork tenant + organization (verified IAM login scope)
  -> IM Cloud application (applicationId, owned by tenant)
       -> environment (development | test | production)
            -> application users, devices, conversations, messages,
               read cursors, sync events, usage
```

- A tenant can create multiple applications from the console.
- Every application gets three environments on creation.
- Data, users, and credentials never cross application or environment boundaries.
- Console operators use the SDKWork IAM dual token. IM never issues platform login sessions.
- Application users are customer-owned communication identities, keyed by your business `userId`.

## 2. Create an Application and Credentials

1. Sign in to the SDKWork IM console and open **IM Cloud** (`/console/cloud`).
2. Create an application with a tenant-unique `appKey` and a display name.
3. Select the application and an environment (start with `development`).
4. Create a **Server key**. The plaintext `imsk_...` secret is shown once — store it
   in your backend secret manager. The console only stores a hash.
5. Optionally create a **Client credential** (`imck_...`) for your client-side
   integration identity. Client credentials never authenticate server APIs.

The same operations exist in the generated backend SDK as
`client.cloud.cloudBackend.applications.create/list/update` and
`client.cloud.cloudBackend.credentials.create/rotate/revoke/list`.

## 3. Server API (Your Backend)

Use the generated server SDK or the generated OpenAPI client. Raw HTTP is only
shown here to explain the wire shape; production integrations use generated SDKs.

```http
POST /im/v3/api/cloud/users
X-API-Key: imsk_<prefix>.<secret>
Content-Type: application/json

{ "userId": "user-10001", "nickname": "Alice" }
```

- `POST /im/v3/api/cloud/users/{userId}/tokens` issues a device-bound IM user
  token. The token carries the exact tenant/organization/application/environment
  scope and expires (default 7 days, max 90 days).
- `POST /im/v3/api/cloud/conversations/{conversationId}/messages` sends as the
  application (`system`) or as a named application user (`senderUserId`).
- `GET /im/v3/api/cloud/users`, `GET /im/v3/api/cloud/conversations/{id}`,
  `GET /im/v3/api/cloud/conversations/{id}/messages`, and
  `GET /im/v3/api/cloud/usage` are available to the server key.
- All list operations use `page_size` + `cursor` query parameters and return
  `data.items` + `data.pageInfo` (`mode: cursor`).
- 64-bit wire values (sequences, counts, usage quantities) are decimal strings.

## 4. Client API (Web / Mobile / Desktop SDK)

Client requests use the IM user token in both SDKWork dual-token headers:

```http
Authorization: Bearer imut.<payload>.<signature>
Access-Token: imut.<payload>.<signature>
```

The generated client family exposes:

- `GET /im/v3/api/cloud/client/me`
- `POST /im/v3/api/cloud/client/conversations/direct` (`peerUserId`)
- `POST /im/v3/api/cloud/client/conversations/groups` (`name`, `memberUserIds`)
- `GET /im/v3/api/cloud/client/conversations` (inbox ordered by last message)
- `GET|POST /im/v3/api/cloud/client/conversations/{conversationId}/messages`
  (`messageType`, `payload`, optional `clientMsgId`, `replyToMessageId`)
- `PATCH /im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}`
  edits the sender's own message content within 15 minutes (`status: edited`,
  `editedAt` set; the message type is immutable)
- `POST .../messages/{messageId}/recall`, `POST .../read`
- `GET|POST .../members`, `PATCH|DELETE .../members/{userId}`,
  `POST .../leave`, `POST .../dissolve`, `POST .../transfer`,
  `PUT .../preferences`
- `GET /im/v3/api/cloud/client/sync?since=&page_size=` for per-user events
- `GET /im/v3/api/cloud/client/me/devices`, `DELETE .../{deviceId}`,
  `POST /im/v3/api/cloud/client/sessions/{sessionId}/revoke`,
  `POST /im/v3/api/cloud/client/logout`

Message sending is idempotent per `(conversation, sender, clientMsgId)`: a retry
returns the original message and does not advance `messageSeq` or metering.
`messageSeq` is monotonically increasing per conversation. A `GET` of history
accepts `before_seq`/`after_seq` and returns messages in ascending sequence.

## 5. Credential Rotation and Revocation

- Rotating a credential creates a new active secret and revokes the old one.
  The console's rotate command returns the new plaintext exactly once via
  `CloudCredentialRotation` (`accepted`, `credential`, `secret`).
- Revoking a credential or disabling an application/environment takes effect on
  the next request.
- Disabling an application or environment stops all its credentials and tokens.

## 6. Media and Extension Boundaries

- IM stores no file bytes. Media messages reference SDKWork Drive objects by
  opaque identifier inside the message payload; Drive owns upload, metadata,
  temporary URLs, and deletion.
- Message types are extensible: `messageType` is a validated token and `payload`
  is a JSON object. Add new types without changing the isolation keys.
- Friends/blacklist, push providers, webhook management, moderation, billing,
  chat rooms/channels, RTC, and Agent surfaces extend the same cloud model
  (tenant → organization → application → environment) and are tracked in the
  requirement document.

## 7. Verification You Can Rerun

```sh
cargo test -p im-cloud-service
cargo test -p sdkwork-routes-im-cloud-open-api --test http_cloud_test
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .
node ../sdkwork-specs/tools/check-pagination.mjs --workspace .
node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .
pnpm test:apis-authority-standard
```

The PostgreSQL integration tests read `SDKWORK_DATABASE_URL` (the canonical
workspace key) or the other standard `SDKWORK_DATABASE_*` environment variables.
