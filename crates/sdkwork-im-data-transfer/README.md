# sdkwork-im-data-transfer

Domain: communication
Capability: im
Package type: rust-crate
Status: standardizing

Generic tiered data transfer engine for Sdkwork IM. It implements channel-based
data transfer with realtime, standard, and bulk delivery tiers, direct/group/
broadcast addressing, UDP/TCP/QUIC/WebSocket/HTTP protocol negotiation, bounded
retention, acknowledgement cursors, idempotent publishing, rate limiting,
fragment reassembly, and backpressure-aware fanout to connected transport links.

## Public API

- `DataTransferRuntime`: channel lifecycle, membership, publish/pull/ack, link
  registration, subscriptions, health readiness, and runtime statistics.
- `wire`: canonical camelCase HTTP/CCP DTOs with int64 wire fields encoded as
  decimal strings.
- `fragment`: payload fragmentation and bounded reassembly.
- `model`: delivery tier, transport protocol, channel, member, message, and
  configuration models.

## Verification

- `cargo test -p sdkwork-im-data-transfer`
- `node ../sdkwork-specs/tools/check-rust-crate-naming-standard.mjs --root .`
- `node ../sdkwork-specs/tools/check-rust-manifest-standard.mjs --root .`

## Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.
