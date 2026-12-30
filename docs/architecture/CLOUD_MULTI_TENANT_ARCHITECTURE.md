# SDKWork IM Cloud Multi-Tenant Architecture

Status: active
Owner: `im-platform`
Updated: 2026-12-29
Specs: `DOMAIN_SPEC.md`, `DATABASE_SPEC.md`, `API_SPEC.md`, `MULTI_TENANT_SPEC.md`,
`SECURITY_SPEC.md`, `PERFORMANCE_SPEC.md`, `LIST_QUERY_SPEC.md`, `DEPLOYMENT_SPEC.md`
Decision: [ADR-20261217](decisions/ADR-20261217-im-cloud-application-scope.md)

This document is the current architectural map for the IM Cloud product line:
DDD bounded contexts, protocol surfaces, data design, memory boundaries, and
distributed / multi-process deployment. It does not duplicate normative spec
text; the specs remain authoritative.

## 1. Product And Tenant Model

```text
verified SDKWork IAM scope (tenant_id, organization_id)
  -> IM application (application_id, customer-owned)
       -> environment (development | test | production)
            -> application users, devices, sessions, conversations,
               messages, read cursors, sync events, usage, audit
```

- Console operators authenticate with the SDKWork IAM dual-token model.
- Application end users are IM-owned communication identities keyed by the
  customer business `user_id` inside one application/environment. They are not
  SDKWork platform accounts.
- Every cloud table and query binds
  `(tenant_id, organization_id, application_id, environment)` from the
  verified credential. Missing scope never widens a query.
- Legacy organisation-chat surfaces (`/im/v3/api/chat/*`,
  `/im/v3/api/social/*`, `/im/v3/api/space/*`) are pre-cloud internal-chat
  contracts. They are not part of the IM Cloud application data plane and must
  not be used to implement customer application data.

## 2. DDD Bounded Contexts

| Bounded context | Code owner | Aggregate / entities | Invariants |
| --- | --- | --- | --- |
| Application Registry | `im-cloud-service::application` | `Application`, `Environment`, `Credential` | tenant-unique `appKey`; 3 environments per app; plaintext key shown once; hashed at rest; rotation revokes old key; disabled app/env stops serving |
| Communication Identity | `im-cloud-service::identity` | `AppUser`, `Device`, `Session`, `UserToken` | business `userId` unique per app/env; token bound to app/env/user/session/device; revocation and disablement take effect immediately; token signature verified before status decisions |
| Messaging | `im-cloud-service::messaging` | `Conversation`, `ConversationMember`, `Message`, `ReadCursor`, `ConversationPreferences` | monotonic per-conversation `message_seq` under row lock; idempotent client message id; role rules for owner/admin/member; recall/edit windows; direct conversation unique per pair; unread derived from read cursor |
| Client Sync | `im-cloud-service::messaging` sync log | `UserEvent` | per-user ordered `event_seq`; same transaction as the state change and payload detail row; catch-up by `event_seq > since` |
| Metering | `im-cloud-service::metering` | `UsageRecord` | one accepted message produces one usage unit; scope + monthly period; summary uses covering index |
| Audit | `im-cloud-service::application` audit helper | `AuditRecord` | application/user/credential management events carry actor, target, app/env scope, timestamp |
| Realtime Delivery | `session-gateway` | `RealtimeSession`, `RouteBinding`, `Subscription`, `Checkpoint`, `Presence` | authenticated connection; scoped subscriptions; durable event window checkpoint; disconnect cleanup; presence cache is reconstructible |
| Media | `sdkwork-drive` | Drive resource IDs | IM stores opaque references only; never file bytes or Drive metadata authority |
| RTC | `sdkwork-rtc` + `im-calls-service` | call signaling sessions | IM owns signaling and scoped handoff; media runtime stays in sibling RTC workspace |
| Knowledgebase | `sdkwork-knowledgebase` | group knowledge space | IM owns membership/owner/lifecycle and opaque launch ticket only |

Routes are thin HTTP adapters over domain services. Repositories/SQL are scoped
to the cloud service; HTTP handlers do not embed business rules or raw SQL.

## 3. Protocol Surface Matrix

| Protocol | Runtime surface | Contract authority | Auth |
| --- | --- | --- | --- |
| HTTP/1.1, HTTP/2 | IM Open API `/im/v3/api/**`, App API `/app/v3/api/**`, Backend API `/backend/v3/api/**`, cloud Open API `/im/v3/api/cloud/**`, cloud Backend API `/backend/v3/api/admin/cloud/**` | authored OpenAPI under `apis/` | SDKWork dual token for app/backend/console; `X-API-Key: imsk_...` for cloud server API; `Authorization` + `Access-Token` app user token `imut.<payload>.<signature>` for cloud client API |
| WebSocket | `/im/v3/api/realtime/ws` (session-gateway) | realtime API path contract + generated SDK realtime transport | auth init frame / session gate; `auth.init`, checkpoint, `events.nack`, pull/push |
| TCP | `SDKWORK_IM_REALTIME_TCP_BIND_ADDR` (session-gateway link transport) | `ccp/tcp/1` length-prefixed frames over JSON/CBOR CCP envelope | link auth bind/handshake; cleartext bind guard for token-bearing links |
| UDP | `SDKWORK_IM_REALTIME_UDP_BIND_ADDR` (session-gateway link transport) | `ccp/udp/1` bounded datagram envelope (<= 64 KiB) | authenticated link session; datagram replay/idempotency at link layer |
| QUIC | `SDKWORK_IM_REALTIME_QUIC_BIND_ADDR` | `ccp/quic/1` length-prefixed streams + TLS 1.3 | TLS certificate + link handshake |
| SSE / MQTT | CCP binding contracts (`ccp/sse/1`, `ccp/mqtt/1`) in `crates/sdkwork-im-ccp-binding-*` | CCP registry/schema descriptors | binding-specific envelope auth; not separate ingress listeners in this repository |

Protocol principles:

- All non-HTTP realtime bindings share the CCP envelope (`ProtocolVersion`,
  `TransportBinding`, `schema`, scope/route, flags, trace id, payload) and JSON
  or CBOR codecs. Frames and datagrams are bounded and validated before decode.
- The protocol registry (`crates/sdkwork-im-ccp-registry`) tracks schema
  descriptors, client compatibility, capability profiles, quotas, rollout and
  kill-switch governance. Release stages and channel policy are explicit.
- HTTP payloads use the `SdkWorkApiResponse` envelope and RFC 9457 problems;
  pagination is cursor-based `pageInfo` with int64 values as decimal strings.

## 4. Data Architecture

- One authoritative PostgreSQL schema per workspace; all IM Cloud tables use
  the `im_cloud_*` prefix and full four-column scope in primary keys, unique
  constraints, and hot indexes.
- Hot rows own identity, status, counters, sequence, and bounded summaries;
  1:1 detail tables own larger JSONB payloads, dual-written transactionally and
  cascade-deleted with the parent. Read paths select detail payloads through
  scoped joins; write paths update both in one CTE where applicable.
- Index policy: match real query predicates/order; drop prefix-duplicate PK /
  unique indexes; partial indexes for claim queues and retention scans;
  covering index for monthly usage summaries.
- Lists use keyset pagination, bounded page sizes (<= 200), and constant
  statement counts per page; no per-row query fan-out.
- Transactional outbox/inbox and immutable commit journal provide integration
  evidence; normalized state is the only business authority.
- Retention expiry uses bounded `retention_until` sweeps with dedicated partial
  indexes.

## 5. Memory And Backpressure Design

- Process memory holds only disposable, reconstructible state: presence cache,
  realtime route/window cache, rate-limit buckets, and membership verdict cache.
- Realtime per-route maps are bounded by entry caps and dropped on disconnect.
- Presence runtime cache enforces an entry and scope cap, evicts offline and
  oldest-seen entries first, and clears the restore marker so durable presence
  state re-hydrates the scope.
- Connection admission uses semaphores for WebSocket, generic links, pre-auth
  sockets, and HTTP in-flight requests; frame and payload byte budgets are
  enforced before allocation/decode.
- External awaits are time-bounded for Redis/database operations; blocking
  PostgreSQL work runs on the blocking pool with pooled connections.

## 6. Distributed And Multi-Process Deployment

- **Stateless HTTP replicas**: cloud Open/Backend route handlers share the
  process-installed PostgreSQL pool and keep no per-request affinity.
- **Realtime session nodes**: each `session-gateway` process registers a unique
  node id, publishes route bindings in the shared route store, and accepts
  WebSocket/TCP/UDP/QUIC clients. Cross-node scope events are published on the
  Redis cluster bus channel for the target node; when no live subscriber exists
  the sender falls back to the durable per-device event pull path.
- **Ordering and idempotency**: `message_seq` is allocated under a row lock on
  the scoped conversation counter; idempotent client message ids are enforced by
  a unique scope+conversation+sender+client id key; per-user sync event
  sequences are allocated in the same transaction as the event row.
- **Workers**: outbox relays, notification/automation workers, retention
  purgers, and dispatch workers claim work in bounded batches with
  `FOR UPDATE SKIP LOCKED`; each process requires a distinct snowflake node id
  and cluster bus secret in multi-node deployments.
- **Graceful shutdown**: drain stops admission, closes listeners, flushes
  checkpoints/disconnect fences/presence, and waits for bounded in-flight work;
  route migration removes the node from the directory.
- **Observability**: readiness checks verify shared pool, realtime plane, and
  required bootstrap registrations; metrics expose connection, queue, lag,
  latency, and trim state.

## 7. Technical Debt And Legacy Boundary

- `docs/archive/` and pre-Canon planning directories are historical only and
  must not receive new design work.
- The legacy organisation-chat service set remains in the workspace for
  standalone internal-chat compatibility, but the IM Cloud contract is
  implemented exclusively in `im-cloud-service` and `im_cloud_*` tables.
- New customer-facing capabilities extend the cloud bounded contexts and are
  exposed through authored OpenAPI + generated SDKs; they do not add columns to
  legacy org-chat tables or create parallel authorities.
- Cloud deployment profiles must only promise the cloud surface; internal
  chat routes are retired from customer-facing compositions rather than
  adapted with compatibility shims.
