# Game Chat Capability Audit And Regression Record

Date: 2027-01-02
Scope: `sdkwork-im` room/conversation messaging, session-gateway data transfer,
generated SDK contracts, and game-industry communication readiness.
Authority: product architecture `docs/architecture/tech/TECH_ARCHITECTURE.md`,
`specs/IM_DATA_TRANSFER_SPEC.md`, `specs/IM_DOMAIN_AND_PERSISTENCE_SPEC.md`.

## 1. Baseline Capability Inventory

| Capability | Baseline state | Evidence |
| --- | --- | --- |
| Match/team room create, get, enter, leave | Present | `services/sdkwork-comms-conversation-service/src/runtime/room.rs` |
| Room kinds `live` / `chat` / `game` with defaults 10,000 / 1,000 / 8 | Present | `crates/im-domain-core/src/room.rs` |
| Game move `DataPart` schema prefix | Present | `game_move_schema_ref`, `tests/room_flow_test.rs` |
| Durable conversation messages, idempotency, read cursors, history | Present | conversation runtime + normalized PostgreSQL |
| Realtime conversation events over session gateway | Present | `services/session-gateway` |
| Tiered data transfer channels (realtime/standard/bulk; direct/group/broadcast) | Present | `crates/sdkwork-im-data-transfer`, ADR-20270102 |
| UDP/TCP/QUIC/WebSocket/HTTP transports with chunking/fragmentation | Present | data transfer runtime + session-gateway bindings |
| Room chat anti-spam rate limit | Live room only, unbounded bucket map | `runtime/policy.rs` before this change |
| Room capacity override per room | Policy field existed, room create ignored it | `CreateRoomRequest` / `room.rs` before this change |
| Game quick-chat/emote/system-notice schema conventions | Not defined | only generic `game.{gameKey}` prefix existed |
| Data channel publish fanout complexity | `O(all links on node)` and scanned every link under channel lock | `DataTransferRuntime::publish` before this change |
| Data publish rate-limit bucket scope | Tenant + principal (organization omitted) | `publish` before this change |
| Game industry guide and readiness checklist | Missing | this document + `docs/guides/game-chat-solution.md` |

## 2. Defects And Gaps Found

1. **OpenAPI/server drift for room creation (P0 regression).**
   `POST /im/v3/api/chat/rooms` accepted an omitted `conversationId` and derived
   the canonical `r_...` id on the server, but the authority and SDK-mirror
   `CreateRoomRequest` still marked `conversationId` as required. The static
   boundary test `scripts/dev/sdkwork-im-pc-room-create-boundary.test.mjs`
   failed. Fixed by removing `conversationId` from `required` and documenting
   optional server derivation in both authority and SDK mirror.
2. **No per-room capacity control (P1 game feature gap).**
   `ConversationPolicy.max_members` existed and was persisted, but room create
   never set it and room enter/view always used the fixed kind default. Squads
   (4 players) and duels (2 players) could not be represented without creating
   a full 8-seat room. Fixed by adding optional `maxMembers` (2..kind default)
   to `CreateRoomRequest`, persistence in conversation policy, enforcement on
   `enter`, and exposure in `RoomView`. Invalid capacity is rejected at create.
3. **Game/chat rooms had no anti-spam limit; live limiter memory was unbounded (P1).**
   Only `live` rooms were rate limited, and the global `BTreeMap` never evicted
   buckets, so long-lived servers with rotating guest/player ids leaked memory.
   Fixed by one bounded `RoomMessageRateLimiter` for `live`/`chat`/`game` with
   per-kind env limits (defaults 5/20/10 per second, cap 60), room-scoped keys,
   expired/oldest eviction at the configured bucket cap (default 50,000), and
   regression tests for burst enforcement and churn bound.
4. **Data channel fanout scaled with total gateway links, not channel subscribers (P1 high-concurrency).**
   Publishing to a channel acquired the channel lock, then iterated every link
   entry in the node and tested membership. A gateway with 100k online players
   and many rooms paid 100k checks per publish. Fixed with a per-channel weak
   subscriber index maintained on subscribe/unsubscribe/unlink; publish now
   iterates only that channel's subscribers, removes dead weak entries, and
   preserves ordered fanout for ordered tiers. Regression test registers 256
   unrelated links and verifies delivery counts/unsubscribe/drop cleanup.
5. **Data publish rate-limit quota crossed organizations (P2).**
   Bucket key was `tenant:principal`, so the same principal id in two
   organizations under one tenant shared a quota. Fixed key to
   `tenant:organization:principal`.
6. **Game message schema conventions were undocumented (P2 product gap).**
   Added canonical constants for quick chat, emote, and system notice `DataPart`
   schemas under the existing custom game prefix and documented client/service
   authority boundaries.
7. **Documentation and regression gate for game solution absent (P2).**
   Added `docs/guides/game-chat-solution.md`, this audit, and
   `scripts/dev/sdkwork-im-game-chat-solution-standard.test.mjs`.
8. **Room-scoped message APIs missing (P1 game integration gap).**
   Game servers typically address a match/room by `roomId`, while messages were
   only addressable by `conversationId`. Added
   `GET/POST /im/v3/api/chat/rooms/{roomId}/messages` (`rooms.messages.list`,
   `rooms.messages.create`) which resolve the canonical room conversation through
   the room runtime and reuse the existing ordered history/post pipeline,
   membership, idempotency, rate limiting, and cursor contracts. Updated the
   authored OpenAPI, SDK mirrors, 9-language generated SDKs, route manifest,
   operation inventory (276 -> 278 operations), docs site verification, and the
   HTTP game-room regression test to post and page through the room-id endpoints.

## 3. Residual Gaps (Roadmap, Not Hidden)

| Gap | Impact | Recommended owner / next step |
| --- | --- | --- |
| Data transfer channel state is process-local (no multi-node replication) | A match/world channel requires player affinity to one gateway replica | Add a reviewed PostgreSQL/Redis durable channel store with cluster event-bus frame forwarding; preserve existing HTTP/CCP/SDK contracts |
| Room create/get/enter/leave only; no room list/update/dissolve dedicated endpoints | Game backend must track room ids itself and use generic conversation update/member APIs | Add paginated `rooms.list` and room policy update/dissolve contracts with cursor pagination |
| Moderation provider hook is external | Customers must integrate content screening themselves | Add approved moderation provider interface through established open-libs/provider boundary |
| Large-scale load evidence not recorded in this pass | No published p95/headroom numbers for 100k+ simulated players | Run remote load test with steady state, 3x peak, p95 latency, drop/queue metrics; record evidence under `docs/` |
| IM Cloud application-scoped game rooms | Cloud application users currently get direct/group conversations, not room-kind rooms | Extend cloud conversation model with `room` type and game room endpoints without duplicating message authority |
| Client game-chat UI (quick phrases/emote rail/room lobby) | Integrators build client UI; SDK exposes room/message primitives | Add PC/H5 game room UI package with i18n and accessibility when product routes are approved |

## 4. Verification Record

Commands are executed on the remote build host
(`sdkwork@api-dev.birdcoder.com`, `/opt/source/sdkwork-space/sdkwork-im`) after
syncing the committed changes; results are appended below after execution.

```bash
cargo test -p sdkwork-im-data-transfer
cargo test -p sdkwork-comms-conversation-service --test room_flow_test
cargo test -p sdkwork-comms-conversation-service --lib room_rate_limiter
cargo test -p sdkwork-comms-conversation-service --test conversation_flow_test room
cargo test -p im-domain-core
cargo check -p session-gateway
cargo test -p session-gateway --test websocket_smoke_test
node scripts/dev/sdkwork-im-room-capability-standard.test.mjs
node scripts/dev/sdkwork-im-pc-room-create-boundary.test.mjs
node scripts/dev/sdkwork-im-game-chat-solution-standard.test.mjs
node sdks/test/verify-im-v3-sdk-family-contract.test.mjs
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .
node ../sdkwork-specs/tools/check-pagination.mjs --workspace .
pnpm run check:pnpm-script-standard
```

Recorded results on the remote host (Ubuntu 26.04, Rust 1.99.1, Node 24.22.0):

- `sdkwork-im-data-transfer`: 30/30 integration tests passed, including the
  new subscriber-index fanout regression; 0 failed.
- `sdkwork-comms-conversation-service` `room_flow_test`: 4/4 passed (game
  create/enter/post, custom capacity enforcement, live and game rate-limit
  bursts).
- `sdkwork-comms-conversation-service` rate-limiter unit tests: 2/2 passed.
- `conversation_flow_test room`: 2/2 passed; normalized writer coverage intact.
- `im-domain-core`: all unit/integration/doc tests passed.
- `session-gateway` check passed; `websocket_smoke_test`: 27/27 passed.
- Static room/game/SDK-family/API/pagination/pnpm-script validators passed.
- IM SDK family regenerated (all 9 language transports) for optional
  `conversationId` and optional `maxMembers`; generator family verification
  passed.
- Full `scripts/run-sdkwork-im-standards-verification.mjs` passed on the remote
  host after syncing: all repository standard checks, the 83-test
  workflow-commercial-gates suite, SDK family contract, `verify-repo`, and the
  embedded IAM workspace audit passed.
- `node docs/sites/scripts/generate-contract-inventories.mjs --check` passed
  after syncing the generated API schema and database inventory docs.
- Additional game-chat polish verified: structured game `DataPart` summaries
  (`Quick chat: ...`, `Emote: ...`, `Notice: ...`) pass `im-domain-core` unit
  tests; HTTP-level `test_chat_room_create_enter_leave_over_http` and
  `test_game_room_capacity_and_quick_chat_over_http` pass through the scoped
  test auth pipeline (capacity rejection + quick-chat history summary), and
  `RoomService` exposes `postGameQuickChat` / `postGameEmote` /
  `postGameSystemNotice`.
- Room-scoped message APIs verified through the HTTP regression using
  `POST/GET /im/v3/api/chat/rooms/room_game_http/messages`; OpenAPI operation
  patterns/envelope validators passed, all 9 SDK transports were regenerated,
  and `docs:verify` reported 278 HTTP operations / 18 source pages / 111
  operation pages all consistent.
- Remote verification used local OpenSSL development headers extracted without
  sudo (`OPENSSL_DIR` under the build user's home) because the host had runtime
  `libssl3t64` but not `libssl-dev`; no repository change depends on that host
  path.
