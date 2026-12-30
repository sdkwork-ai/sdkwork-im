# ADR-20261217-im-cloud-application-scope

Status: accepted
Requirement: REQ-2026-1217
Owner: `im-platform`
Date: 2026-12-17
Specs: `DOMAIN_SPEC.md`, `API_SPEC.md`, `DATABASE_SPEC.md`, `IAM_SPEC.md`,
`SECURITY_SPEC.md`, `COMPONENT_SPEC.md`, `ARCHITECTURE_DECISION_SPEC.md`,
`MULTI_TENANT_SPEC.md`, `DEPLOYMENT_SPEC.md`

## Context

SDKWORK IM Cloud (PRD V1.1) is a developer- and enterprise-facing communication
SaaS. A customer tenant creates multiple IM applications; each application has
its own users, conversations, messages, groups, statistics, and credentials, and
each application has development, test, and production environments. The
customer's back end creates communication users and issues their login
credentials; end users are not SDKWork platform accounts.

The pre-launch implementation in this repository was built as one internal
organisation chat: every table is scoped by `(tenant_id, organization_id)`, end
users are assumed to be SDKWork IAM users, and there is no application registry,
application credential, per-application environment, usage meter, or developer
console. Adding an optional `application_id` column to that model would leave
the wrong identity and isolation model in place and would make an application
a filter rather than an isolation boundary. The product is pre-launch, so a
direct contract correction is allowed and preferred over compatibility shims.

## Decision

### 1. Isolation hierarchy

IM Cloud has exactly this hierarchy:

```text
verified SDKWork IAM scope (tenant_id, organization_id)
  鈹斺攢鈹€ IM application (application_id, customer-owned, tenant/org-owned)
        鈹斺攢鈹€ environment (development | test | production)
              鈹斺攢鈹€ application users, devices, sessions, conversations,
                  messages, read state, sync events, usage, audit
```

Every IM Cloud table is keyed by `(tenant_id, organization_id, application_id,
environment)`; every read/write predicate binds all four values from the
verified credential scope. A missing value never widens a query. The
organization column follows DATABASE_SPEC DB089 (`'0'` for a TENANT login) and
is never removed by the IM Cloud model.

### 2. New bounded context

`im-cloud-service` owns the cloud domain. Its tables use the `im_cloud_*`
prefix family and are registered in the canonical table registry. It has no
dependency on the legacy organisation-chat services (`conversation_runtime`,
`social-service`, `space-service`, session gateway, etc.); those remain the
previous internal-chat design and are not part of the IM Cloud contract.

The legacy organisation-scoped `/im/v3/api/chat/*`, `/im/v3/api/social/*`, and
`/im/v3/api/space/*` behaviour must not be exposed as IM Cloud application
data. Their retirement is tracked separately; this ADR does not bless a second
data model for customer applications.

### 3. Identity and credentials

- Console operators use the SDKWork IAM dual-token context through the
  standard `/backend/v3/api/admin/cloud/*` surface. IM does not implement a parallel
  platform login, session, or role system.
- Application users are IM-owned communication identities keyed by the
  customer's business `user_id` inside `(application, environment)`. They
  carry optional `platform_user_id` correlation only.
- The application server authenticates with an IM server key
  (`imsk_<prefix>.<secret>`). The key hash and lookup prefix are stored; the
  plaintext is returned once at creation or rotation.
- The server issues a user token for a device. IM signs it with a per-application
  secret and validates the backing session, device, user, application, and
  environment rows on every request. Revoking a session or device takes effect
  immediately.
- Client credentials (`imck_`) exist for client-side integration identity and
  are never accepted as a server key.
- Credential rotation creates a new active credential and then revokes the old
  one; listing never returns the plaintext. Revocation is effective on the next
  request.

### 4. API surfaces

| Surface | Prefix | Credential | Purpose |
| --- | --- | --- | --- |
| Open API (server) | `/im/v3/api/cloud/*` | `X-API-Key: imsk_...` | Customer back end: users, tokens, system/user messages, groups, usage |
| Open API (client) | `/im/v3/api/cloud/client/*` | `Authorization: Bearer imut.<payload>.<signature>` plus matching `Access-Token` | End-user SDK: inbox, messages, membership, read, sync, devices |
| Backend API | `/backend/v3/api/admin/cloud/*` | IAM dual token | Developer console: applications, environments, credentials, users, usage |

Open API routes declare `RouteAuth::ApiKeyOrDualToken`, the profile required
by the IM SDK family generator. Server operations use `X-API-Key` with the
application server key. Client operations use the SDKWork dual-token pair with
the application user token in *both* `Authorization: Bearer` and `Access-Token`
(the IM credential resolver rejects mismatched halves and validates the token as
an application user session). Client routes reject server-key principals and
server routes reject user-token principals in the handler. Console routes
remain on the IAM pipeline. This preserves API_SPEC surface classification: no
new `/im/v1` prefix, no ambient tenant/application selector, and no raw
authentication headers outside the generated SDK and state layer.

### 5. Message and conversation semantics

- A conversation is the single aggregate for direct and group collaboration;
  group metadata lives on the conversation. `im_cloud_conversation_members`
  carries role, state, mute, and nickname.
- Messages have a monotonic per-conversation `message_seq` allocated under a
  row lock. `message_id` is an opaque string. `(scope, conversation, sender,
  client_msg_id)` is unique: a retry returns the original message and does not
  advance the sequence or metering.
- Delivery state is explicit: accepted at persistence, read at the user's
  read cursor. The service never reports accepted as delivered or read.
- Message types are extensible: `messageType` is a validated token and
  `payload` is an arbitrary JSON object. Media messages reference Drive
  resources by opaque ID; IM stores no file bytes and never duplicates Drive
  file management.
- Each user has an ordered sync event log (`im_cloud_user_events`) for
  multi-device catch-up; per-conversation read cursors and conversation
  preferences complete the multi-device state.
- Recalling a message marks it recalled and hides its payload from message
  views. The sender may recall within the configured window; owner/admin may
  recall at any time.

### 6. Reuse of sibling SDKWork capabilities

- `sdkwork-iam`: console identity, tenant/organization scope, platform
  membership and permission context. IM consumes verified claims only.
- `sdkwork-drive`: file/media object ownership. IM stores Drive references on
  message payloads only.
- `sdkwork-space` / `sdkwork-ui`: console layout, tables, forms, filters,
  pagination, dialogs, notifications and audit presentation. IM adds only
  IM-specific application/user/credential/usage pages.
- `sdkwork-utils`: hashing, HMAC, base64url, random IDs.
- `sdkwork-web-framework`: request context, route manifest, RFC 9457 errors,
  response envelope and interceptors.

No sibling capability is reimplemented in IM.

### 7. Cloud deployment

The cloud build keeps the existing container packaging and topology profile
mechanism. IM Cloud state is PostgreSQL-only; the application route assembly
mounts the cloud open-api and backend-api routes. The cloud profile is the
default deployment profile. Readiness still comes from the shared process
readiness check and the shared IM database pool.

## Consequences

- The IM Cloud contract is contract-first. Every new failure is a typed
  `CloudErrorKind`; handlers map it to the canonical RFC 9457 problem.
- Legacy organisation-chat code paths that assume IAM users are communication
  users are not a valid implementation of this ADR. They must not be mounted in
  a cloud deployment once the cloud surface replaces them.
- Cross-application communication is never implicit. A future feature that
  spans applications must declare an explicit tenant authorization and a
  separate contract.
- Adding usage metrics, message types, environments, or notification channels
  extends configuration/payloads; it does not change the isolation keys.

## Alternatives considered

1. **Add `application_id` to the existing organisation tables.** Rejected: the
   existing user identity, conversation lifecycle, space/group split, and
   gateway session model all assume IAM users; adding a column would retain
   multiple sources of truth for group membership and would not provide an
   application-scoped credential boundary.
2. **Treat each IM application as an IAM organization.** Rejected: IAM
   organisations model enterprise membership; application users are customer
   business users, and environments are IM domain facts. Reusing IAM
   organisations would conflate identities and break the single hierarchy.
3. **Keep the old chat API and bolt a new cloud facade on top.** Rejected: two
   data planes would violate one-authority-per-fact and leave the customer
   application scope advisory.
