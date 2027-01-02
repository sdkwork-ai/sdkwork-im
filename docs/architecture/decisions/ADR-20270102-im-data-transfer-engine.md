# ADR-20270102: Tiered Data Transfer Engine For IM

- Status: Accepted
- Owner: SDKWork IM maintainers
- Date: 2027-01-02

## Context

SDKWork IM already delivers durable chat messages and realtime event windows, and
provides CCP link transports for WebSocket, TCP, QUIC, SSE, MQTT, and UDP. Game,
IoT, collaboration, and live-room workloads also need first-class data transfer:
small low-latency player-state updates that tolerate loss, reliable ordered state
and chat data, and larger flow-controlled payloads that must not starve realtime
traffic.

The capability must stay generic (not game-specific), reuse IM authentication
and tenant/organization isolation, support 1:1, group, and broadcast addressing,
work over UDP/TCP/QUIC/WebSocket/HTTP, expose generated SDK access, and remain
safe under high concurrency and partial failures.

## Decision

1. **Tiered delivery classes**
   - `realtime`: best-effort low-latency transfer (UDP preferred), bounded queue
     with drop accounting, short default TTL, no acknowledgement requirement.
   - `standard`: reliable ordered transfer with retention, cursor pull, and
     acknowledgement cursors (TCP/QUIC/WebSocket or HTTP fallback).
   - `bulk`: low-priority store-and-forward transfer for larger payloads with
     tier-specific payload caps and retention.
   - HTTP is rejected for the `realtime` tier because it breaks the low-latency
     contract.

2. **Channel model** (`DataTransferRuntime`, `sdkwork-im-data-transfer`)
   - `direct`: canonical two-principal channel keyed by tenant/organization and
     sorted principal ids; creation is idempotent.
   - `group`: owner-managed membership; any active member may publish.
   - `broadcast`: subscribers may self-join as `subscriber`; only owner/publisher
     roles may publish.
   - Channel policy includes allowed protocols, max members, max payload bytes,
     TTL, retention bound, and metadata. Membership, role, tenant, and
     organization checks are enforced on every read and write.

3. **Runtime mechanics**
   - Per-channel sequence numbers are monotonic and assigned under a short
     channel lock; channels are sharded via `DashMap` for cross-channel
     concurrency.
   - Publishing is idempotent per `(sender, clientMessageId)` within retained
     history; payload bounds are enforced against tier and channel limits.
   - Per-principal token buckets provide bounded burst and publish rate limiting
     with `retry_after_ms` on rejection.
   - Fanout uses bounded per-link queues. Realtime overflow drops frames and is
     counted separately from reliable/backpressure drops; retained history keeps
     reliable/bulk messages recoverable through cursor pull.
   - Retention is bounded per channel and trims oldest messages with an exposed
     `trimmedThroughSeq`. Acknowledgement cursors are monotonic per member.
   - UDP pushes fragment payloads into bounded 1 KiB chunks with FNV-1a checksum
     metadata; SDK reassembly enforces limits, duplicate handling, and checksum
     validation. UDP data sessions use short-lived bearer tokens issued in the
     `auth_ok` frame after full IAM token verification.

4. **Protocol and API surfaces**
   - HTTP under `/im/v3/api/data/*` for channel CRUD, membership, publish, pull,
     acknowledge, and runtime stats. Create/write operations return 201 and
     delete operations return 204 per API_SPEC operation patterns.
   - CCP business commands `data.subscribe`, `data.publish`, `data.pull`,
     `data.ack` over authenticated WebSocket/TCP/QUIC links and stateless UDP
     datagrams. Outbound `data.frame` and `data.fragment` frames share the existing
     session/route/authorization boundary.
   - OpenAPI contract is the authority; all nine language transport SDKs are
     regenerated. The TypeScript composed SDK adds `client.data` for channel
     management and `live.data` for realtime subscribe/publish/pull/ack with a
     reassembling, checksum-validating data stream client.

5. **Observability and readiness**
   - `DataTransferRuntime::stats()` exposes channel/link counts, publish and
     delivery counters, realtime/backpressure drop counters, rate-limit and
     duplicate counters, trimmed message count, and pending messages.
   - Tuning is available through `SDKWORK_IM_DATA_*` environment variables with
     conservative defaults (32 KiB realtime payload, 1 MiB standard, 4 MiB bulk,
     500 msg/s sustained, 1000 burst, 512-frame link queue).

## Consequences

- Realtime game state can be delivered on UDP with predictable tail behavior
  while reliable state and bulk payloads remain recoverable and flow-controlled.
- The runtime is process-local by default, matching session-gateway's existing
  standalone deployment model. Multi-node fanout continues to rely on the
  existing cluster route plane; durable cross-node channel persistence can be
  added behind the store seam without changing the HTTP/CCP/SDK contract.
- Every data operation is tenant/organization scoped and requires membership,
  preventing cross-tenant or cross-channel leakage.
