# REQ-2026-1217: IM Cloud multi-tenant application scope

Status: accepted
Owner: `im-platform`
Date: 2026-12-17
Product authority: [SDKWORK IM Cloud PRD V1.1](../prd/SDKWORK-IM-Cloud-PRD.md)
Architecture: [ADR-20261217](../architecture/decisions/ADR-20261217-im-cloud-application-scope.md)

## Goal

Turn the pre-launch IM implementation into a cloud-deployable, multi-tenant
communication service in which each customer tenant owns multiple isolated IM
applications, each application has development/test/production environments,
application end users are customer-owned communication identities, and
applications integrate through generated SDKs and server APIs using
application credentials.

## Acceptance criteria

### Tenant, application, and environment

1. A tenant can create, list, read, update, enable, and disable multiple IM
   applications through the console backend API. Application identity includes
   a tenant-unique `appKey`, display metadata, type, and status.
2. Creating an application creates the three environments `development`,
   `test`, and `production`.
3. Application data (users, devices, sessions, conversations, members,
   messages, read cursors, sync events, usage, audit) is isolated by tenant,
   organization, application, and environment. A query can never widen past a
   missing scope value.
4. Application and environment enabled state is checked on every credential
   resolution; disabled applications and environments stop serving.

### Credentials

5. The console can create list-only (no plaintext) client credentials (`imck_`)
   and server keys (`imsk_`); create returns the plaintext exactly once.
6. The console can rotate a credential (new credential active, old credential
   revoked) and revoke a credential immediately.
7. Only server keys authenticate the server Open API. User tokens never
   authenticate the server Open API, and server keys never authenticate client
   endpoints.
8. Credential secrets are stored as SHA-256 hashes with a lookup prefix only;
   list/read responses never include a secret or hash.

### Application users and devices

9. The server API can create, read, update, list, disable, and deactivate
   application users; `userId` is unique inside an application/environment and
   need not be an SDKWork account.
10. A server key can issue a device-bound login token for an active application
    user. The token carries the exact application/environment scope and expires.
11. User tokens are revoked by session, by device, and by user status change.
12. A user can list devices and revoke devices; multi-device sessions are
    supported.

### Conversations and messages

13. A user can create or reuse a one-to-one conversation and create a group
    conversation with an owner and members; the creator cannot forge another
    owner from a client.
14. Members can list the inbox ordered by last message time with cursor
    pagination, see unread counts, pin/mute/hide a conversation, and mark a
    conversation read.
15. A member can send an extensible message (`messageType` + JSON payload) with
    an optional client message id. Retrying the same client message id returns
    the original message, does not create a second sequence, and does not
    double-count usage.
16. Members can page message history (before/after sequence cursors), and
    message views expose `accepted`/`recalled`/`deleted` separately from the
    read cursor.
17. `GET /im/v3/api/cloud/client/sync?since=` returns ordered per-user events
    (message created, recalled, conversation updated, read, membership) for
    multi-device catch-up.
18. Group membership supports add, remove, leave, dissolve (owner), transfer
    owner, role change, nickname, mute; owner cannot leave without transfer or
    dissolve, and member limits are enforced.
19. A sender can recall a message within the configured window; a group owner
    or admin can recall at any time; recalled payload is not returned in views.
20. The server API can send messages as system or as an application user and can
    read conversations and history without a user membership requirement.

### Metering and operations

21. Each accepted message writes one usage record scoped by tenant,
    organization, application, environment, metric, and period. Usage summary
    is queryable by month.
22. Application/user/credential management events write audit records with
    actor, target, application, environment, and timestamp.
23. Cloud routes are mounted in the API assembly with the standard SDKWork
    interceptors, response envelope, route manifest, and RFC 9457 errors.

### Reuse and boundaries

24. Console identity uses SDKWork IAM context (no parallel platform login).
25. Media remains Drive-owned; IM message payloads hold opaque Drive
    references only.
26. The cloud service does not import legacy organisation-chat services or
    tables for its business logic.

## Verification

- `cargo test -p im-cloud-service` (domain integration against PostgreSQL)
- `cargo check -p sdkwork-routes-im-cloud-open-api -p sdkwork-routes-im-cloud-backend-api`
- `pnpm db:validate`, `pnpm db:contract:check`
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .`
- API contract validators for the added OpenAPI operations.
- The existing static gate suite for touched surfaces, plus the cloud
  route-assembly smoke test.

## Out of scope for this requirement

Billing orders/invoices, push provider delivery, content moderation providers,
webhooks, RTC media, Agent execution, chat rooms/channels, and rich media
preview. These extend the cloud model through the extension points declared in
the ADR and do not change the isolation keys.
