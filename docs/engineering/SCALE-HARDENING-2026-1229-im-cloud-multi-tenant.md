# IM Cloud Multi-Tenant Scale Hardening (2026-12-29)

Status: evidence
Owner: `im-platform`
Scope: IM Cloud data plane (`im-cloud-service`), IM database lifecycle,
session-gateway presence runtime, and multi-tenant cloud deployment design.

## 1. Audit Summary

The regression pass reviewed the cloud data plane against the repository
standards (`DATABASE_SPEC.md`, `API_SPEC.md`, `LIST_QUERY_SPEC.md`,
`MULTI_TENANT_SPEC.md`, `SECURITY_SPEC.md`, `PERFORMANCE_SPEC.md`) and the
cloud contract in
[ADR-20261217](../architecture/decisions/ADR-20261217-im-cloud-application-scope.md).

Findings that were fixed in this pass:

1. Group message fan-out executed `2 * N` SQL statements per message (one
   sequence upsert and one event insert per joined member). A 500-member group
   therefore issued about 1,000 round trips inside one transaction.
2. Group creation and batch member addition issued per-member validation reads,
   per-member membership/read-cursor inserts, and per-member event writes.
   `add_members_sync` additionally checked out a second pooled connection while
   the transaction connection was held, which could exhaust a small pool under
   concurrency.
3. Direct and group conversation creation, and direct inbox listing, used
   per-row queries for members and direct-chat peer hydration.
4. Application listing loaded environments with one query per application.
5. Repeated `mark_read` calls at the same sequence appended duplicate
   `conversation.read` sync events, amplifying per-user event logs for
   multi-device clients.
6. The cloud usage summary index was metric-first, forcing a monthly summary to
   scan every historical metric row for the scope.
7. The session-gateway presence runtime cache kept every principal/device
   entry for the life of the process even though presence state is fully
   reconstructible from the durable `PresenceStateStore`.

## 2. Database And Query Changes

### 2.1 Constant-statement cloud write paths

`services/im-cloud-service/src/messaging.rs`:

- `append_conversation_event` is now a single data-modifying CTE that selects
  joined members, increments their per-user event counters, inserts
  `im_cloud_user_events`, and dual-writes `im_cloud_user_events_detail`.
- `append_user_events` batches the same fan-out for an explicit user-id array
  using `unnest($ids::text[])`.
- `append_user_event` allocates the sequence, inserts the event, and inserts
  its detail row in one statement.
- `create_group_conversation_sync` validates all requested users in one
  `user_id = ANY($ids)` query and inserts members/read cursors with set-based
  `INSERT ... SELECT ... FROM unnest(...)` statements.
- `add_members_sync` locks the conversation row (`FOR UPDATE`) for the
  max-members check, validates users and reads existing memberships in two
  set-based reads inside the same transaction (no second pooled connection),
  batch-inserts members/read cursors, and emits joined events through the
  batched fan-out helper.
- `create_direct_conversation_sync` uses `upsert_direct_members` for both the
  existing and new conversation paths.
- `list_conversations_sync` batch-hydrates `peerUserId` for the direct
  conversations on the page with one grouped `ANY($ids)` query.
- `list_messages_inner_sync` and `list_sync_events_sync` read payloads from the
  scoped detail tables, matching the single-message read path and keeping the
  hot rows slim.
- `mark_read_sync` only advances the cursor when the new sequence is greater
  than the stored cursor; an unchanged or older sequence returns the current
  cursor without appending another sync event.
- `send_message_inner_sync` allocates the next per-conversation sequence with
  a single `INSERT ... ON CONFLICT DO UPDATE ... RETURNING last_seq` statement
  (replacing insert + `SELECT FOR UPDATE` + update), and inserts the message,
  dual-writes its payload detail, updates the conversation summary, and
  returns the message view in one data-modifying CTE instead of separate
  statements plus a post-commit re-read.

`services/im-cloud-service/src/messaging.rs` (2026-12-31 regression pass):

- `send_message_inner_sync` now locks the conversation row (`FOR UPDATE`) for
  the whole send transaction. This serializes concurrent sends and same
  `clientMsgId` retries within one conversation (the unique
  `uk_im_cloud_messages_client` index can no longer turn an idempotent retry
  into a conflict), prevents a message from committing after a concurrent
  dissolve, and follows the same conversation-row-first lock order as
  membership mutations to avoid deadlocks. The server-side sender status is
  also read inside the same transaction/connection instead of checking out a
  second pooled connection through `get_user_sync`.
- `create_direct_conversation_sync` acquires a transaction-scoped advisory lock
  keyed by the scoped direct pair before looking up or inserting, so two
  simultaneous opens of the same direct chat converge on one conversation
  instead of one failing on the unique `direct_key` index.
- `update_conversation_sync` locks the conversation row before reading the
  actor's membership/role, matching ownership transfer, dissolve, and member
  mutation locking so concurrent role changes serialize with metadata updates.
- `list_sync_events_sync` fetches `limit + 1` rows to report
  `pageInfo.hasMore` accurately instead of treating a page that is exactly
  full as having another page.
- Message integrity and privacy: `send_message_inner_sync` validates
  `replyToMessageId` against the same scoped conversation; editing the latest
  message refreshes `last_message_summary`; recalling the latest message
  clears `last_message_summary` so recalled text never survives in inbox
  previews; `recall_message_sync` authorizes the actor before the idempotent
  already-recalled early return (an unrelated member no longer receives a
  success response); re-adding a previously removed/left member clears a
  stale `muted_until` (membership re-join starts fresh).
- `issue_user_token_sync` resolves user, application, and environment status in
  the same scoped lookup and fails closed when the application or environment
  is disabled, matching `verify_server_key_sync` and `verify_user_token_sync`.
- Identity management audit coverage: `create_user_with_actor_sync`,
  `update_user_with_actor_sync`, `issue_user_token_with_actor_sync`,
  `revoke_device_with_actor_sync`, and `revoke_session_with_actor_sync` write
  scoped `im_cloud_audit_records` events (`user.created`, `user.updated`,
  `user.token_issued`, `device.revoked`, `session.revoked`) in the same
  transaction as the state change. Existing `*_sync` methods remain
  source-compatible and delegate with the application or user as actor; route
  handlers pass the verified API key credential id (`api-key`) or console IAM
  user id (`iam-user`).

`services/im-cloud-service/src/application.rs`:

- `list_applications_sync` loads all environments for the page in one query and
  groups them by application id.
- `rotate_credential_sync` is now a single transaction that locks the active
  credential row (`FOR UPDATE`), verifies the application and environment are
  active, inserts the replacement credential plus detail row, writes both
  creation/revocation audit records, and revokes the old credential atomically.
  Concurrent rotations of one credential serialize so exactly one replacement
  is created and no orphan active secret can survive a failed second step.
  Credential insert SQL is shared with `create_credential_sync` through an
  internal helper.

Statement complexity per request:

| Operation | Before | After |
| --- | --- | --- |
| Send message to an N-member group | O(N) (about 2N + 12) | O(1) (about 7 statements, no post-commit re-read) |
| Create group with N members | O(N) validation + 2N inserts | O(1) (5 statements) |
| Add N members | 3N + 2 (plus nested pool checkout) | O(1) (about 10 statements) |
| List conversation page of M chats | 1 + M (direct peer queries) | 2 |
| List application page of M apps | 1 + M | 2 |
| Mark read unchanged cursor | 5 + 1 event | no cursor write and no event |

All statements keep the full `(tenant_id, organization_id, application_id,
environment)` predicate on every table and CTE, including the event counter
upsert and detail-table inserts.

### 2.2 Credential and user-token resolution hot path

`services/im-cloud-service/src/application.rs` and `identity.rs`:

- `verify_user_token_sync` previously issued five sequential queries on every
  client request (application, environment, session, user, device). It now
  resolves the application token secret, application/environment status,
  session state/expiry/revocation, user status, and device status in one
  scoped `LEFT JOIN` query. Signature verification still runs before any
  status decision, and every revocation or disabled row still fails closed
  with the same error semantics.
- `verify_server_key_sync` previously executed an
  `UPDATE im_cloud_credentials SET last_used_at = NOW()` on every
  authenticated server request, turning the credential row into a
  cross-request write bottleneck. The SELECT now carries `last_used_at` and
  the update is throttled to at most once per 60 seconds per credential;
  last-used telemetry remains best-effort and never gates authentication.
- `issue_user_token_sync` resolves user status and application token secret
  in one scoped lookup, then upserts the device, inserts the session, and
  updates user last-active in one data-modifying CTE instead of two reads and
  three separate writes.
- `load_conversation_view` hydrates the direct-chat `peerUserId` with a scoped
  correlated subquery and enforces joined membership in the primary lookup
  instead of issuing a separate peer query and membership query for every
  single-conversation read; the explicit membership probe remains only on the
  not-found error path to preserve the forbidden-vs-not-found response split.
- `edit_message_sync` and `recall_message_sync` return the updated message
  view directly from their update/detail CTEs instead of issuing a post-commit
  `get_message_sync` read; `mark_read_sync` resolves joined membership and the
  conversation sequence bound in one scoped query.
- `list_messages_inner_sync` enforces the caller's joined membership inside
  the scoped message/detail query with an `EXISTS` predicate and only probes
  membership when the page is empty, removing a separate membership query from
  every successful history read while preserving the forbidden error for
  non-members and empty pages for members.
- `create_direct_conversation_sync` validates the peer inside the creation
  transaction and both direct/group creation load their response view inside
  the same transaction before commit, collapsing three/pooled connection
  acquisitions into one and removing the post-commit view query; the obsolete
  `get_user_ref` helper was removed.
- `update_conversation_sync`, `add_members_sync`, `remove_member_sync`, and
  `transfer_owner_sync` build their returned `ConversationView` inside the
  mutation transaction before commit instead of opening a second pooled
  connection and re-reading the conversation after commit.
- Fixed list pagination cursors for applications, application users, and
  conversation members: `pageInfo.nextCursor` is now encoded with the same
  `IdCursor` format the decoders accept, instead of returning a raw id that the
  next request rejected.
- `update_user_sync` now appends a per-user `user.updated` sync event in the
  same transaction as the profile/status update so multi-device clients can
  refresh cached user identity through `cloudClient.sync` / `me`. The
  TypeScript SDK adds explicit credential modes (`createSdkworkIamClient`,
  `CloudServerClient` with `imsk_` keys, `CloudAppUserClient` with `imut.`
  tokens and `syncProfile`) and exposes the generated `cloud` API on
  `ImSdkClient`; all nine generated language transports are covered by the
  cloud SDK parity gate.

### 2.3 Usage summary covering index

`database/migrations/postgres/0047_im_cloud_usage_summary_index.up.sql`
replaces `idx_im_cloud_usage_records_metric` with
`idx_im_cloud_usage_records_summary` on
`(tenant_id, organization_id, application_id, environment, period, metric)
INCLUDE (quantity)`. The monthly usage summary filters by scope and period and
aggregates `SUM(quantity)` by metric, so the new index supports a bounded
index-only scan while the old index left `period` behind `metric`.

The baseline snapshot, `database/README.md`, the migration contract test
`tests/contract/0047_im_cloud_usage_summary_index-indexes.contract.test.mjs`,
and the database framework standard test were updated consistently. The
migration is reversible and uses concurrent index operations outside a
transaction.

## 3. Memory Design

- IM Cloud payload-bearing rows already keep bounded JSONB payloads and
  dual-write 1:1 detail rows; the list/read paths were aligned to the detail
  tables in this pass.
- `session-gateway` realtime state already bounds rebuildable per-route maps
  (`REALTIME_CLIENT_ROUTE_MAPS_MAX_ENTRIES`) and drops route state on
  disconnect.
- `PresenceRuntime` previously retained entries for every principal/device
  observed by the process. It now enforces
  `SDKWORK_IM_PRESENCE_CACHE_MAX_ENTRIES` (default `100000`, minimum `16`) and
  a scope cap. Eviction prefers offline entries and oldest `last_seen_at`
  first, drops touched scopes from `restored_principals`, and re-hydrates the
  complete scope from `PresenceStateStore` on the next access. Maintenance is
  throttled (`PRESENCE_RUNTIME_CACHE_MAINTENANCE_INTERVAL = 64`) so the steady
  state path stays O(1).
- Every cache in this path remains disposable: durable presence state is the
  source of record and correctness never depends on cache residency.

## 4. Multi-Tenancy

- The cloud isolation hierarchy remains
  `tenant -> organization -> application -> environment`. Cloud tables keep all
  four scope columns in primary keys, unique constraints, and hot-path indexes;
  every query in the changed paths binds all four values from a validated
  `AppScope` or `UserScope`.
- Missing scope fields fail closed in `validate_admin_scope`,
  `validate_app_scope`, and `validate_user_scope`; no query widens when a scope
  value is absent.
- The batch CTEs use `unnest` / `SELECT ... FROM members` filtered by the full
  scope, so batching does not relax isolation.
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .` passes
  with zero findings after the change.

## 5. Distributed And Multi-Process Deployment Design

The cloud profile keeps PostgreSQL as the single durable authority and Redis as
the cross-node coordination/cache layer:

- **Stateless HTTP replicas**: IM Cloud Open API and Backend API handlers share
  the process-installed PostgreSQL pool (`sdkwork_im_database_pool`) and carry
  no per-connection state; any replica can serve any request.
- **Realtime session nodes**: `session-gateway` processes register a unique
  node id (`SDKWORK_IM_REALTIME_NODE_ID`), publish route bindings in the shared
  route store, and use the Redis cluster bus (`cluster:route:{node_id}`) to
  forward scope events to the node that owns the device route. A publish with
  no live subscriber fails and the caller falls back to the durable per-device
  event pull path, so node loss does not lose messages.
- **Ordered writes per conversation**: `message_seq` is allocated under a row
  lock on the scoped conversation counter, which serializes writers for one
  conversation across replicas while unrelated conversations proceed in
  parallel.
- **Sync fan-out durability**: per-user sync events and their payload detail
  rows are written in the same transaction as the message and its conversation
  summary; clients catch up by `event_seq > since` per user, independent of
  which gateway node handled earlier requests.
- **Graceful drain/rebalance**: route drain and reconnect use the existing
  disconnect fences and route directory; the presence cache change performs no
  I/O while holding its mutex, so it cannot block gateway shutdown or heartbeat
  paths.
- **Capacity guidance**: keep per-process database connections bounded by the
  shared pool configuration, size Redis `cluster:route:*` subscriptions per
  active node, and treat the presence cache limit as a per-process memory
  budget. Multi-node deployments must set distinct `SDKWORK_IAM_ID_NODE_ID` /
  snowflake node ids and the cluster bus secret.

## 6. Verification Evidence

Executed on 2026-12-29:

- `cargo check -p im-cloud-service --tests` (isolated offline workspace against
  the same sources): passed.
- `cargo test -p im-cloud-service --test cloud_core_test` against PostgreSQL
  with the cloud migrations applied to an isolated schema: 12 passed, 0 failed,
  including the new
  `large_group_batch_fanout_membership_and_inbox_hydration` test covering a
  60-member group message fan-out, 20-member batch add, direct inbox peer
  hydration, and repeated mark-read event suppression; plus regression tests
  for conversation metadata/member controls, message history cursors,
  server-send/recall/edit permissions, application/member/inbox/event cursor
  pagination, and cursor encoding. The credential lifecycle test also asserts
  that immediate server-key reuse does not rewrite `last_used_at`.
- `cargo test -p im-cloud-service --lib`: 4 passed, 0 failed, covering cursor
  encode/decode, scope validation, and canonical error-to-HTTP status mapping.
  The integration suite also covers device listing/revocation, token issuance
  validation, preferences partial updates, message input bounds, read-cursor
  clamping/no-regression, usage summary period validation, server-side
  conversation lookup, and `user.updated` sync event emission.
- Cloud user lifecycle regression coverage (`user_updates_validation_and_list_cursor`
  and `validation_devices_usage_and_mark_read_bounds`):
  `list_users_sync` resolves the hot-row page first and batch-hydrates
  `im_cloud_users_detail` payloads only for returned page ids (constant two
  statements, no hot-row JSONB reads); updating a missing user fails without
  committing a stray `user.updated` event; disabling/deactivating a user revokes
  active sessions in the same transaction, and reactivating does not resurrect a
  previously issued `imut.` device token.
- Application control-plane consistency: `update_application_sync` locks the
  application row inside the transaction and preserves omitted fields/settings;
  `list_credentials_sync` reads scopes from `im_cloud_credentials_detail` rather
  than the hot credential row; `get_credential_sync` validates the admin scope
  and normalized environment before lookup.
- Conversation sync fan-out consistency: `update_conversation_sync` locks the
  conversation row and appends `conversation.updated` to every joined member
  (`updatedBy`); `leave_conversation_sync` locks the conversation row and emits
  `conversation.member_left` to remaining members; `remove_member_sync` notifies
  both the removed member and the remaining joined members with `userId` and
  `removedBy` context. Client message sends enforce the member's `mutedUntil`
  window and fail with a forbidden error while the mute is active.
  `update_member_sync` appends `conversation.member_updated` (with `userId`,
  `updatedBy`, role, nickname, and `mutedUntil`) to the target member and actor;
  `set_conversation_preferences_sync` runs in a transaction and appends
  `conversation.preferences_updated` (`pinned`/`muted`/`hidden`) to the actor
  for multi-device preference sync. `recall_message_sync` locks the message row
  (`FOR UPDATE OF m`) before validating/idempotently returning it, and repeated
  recalls emit exactly one `message.recalled` event per member. Membership
  mutations (`add/remove/update member`, `leave`, `dissolve`, `transfer
  ownership`) lock the conversation row first so concurrent ownership, limit,
  role, and dissolve checks serialize against the same authoritative state.
  User `platformUserId` linkage is trimmed and bounded to 128 characters without
  control characters; credential scope lists are capped at 64 entries before
  storage. New direct and group conversations append a single
  `conversation.created` event (conversation id/type/creator) to every joined
  member in the creation transaction; reopening an existing direct conversation
  is idempotent and does not emit another event.
- TypeScript SDK: `node --test sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/tests/cloud-module.test.mjs`
  (3 passed) verifies IAM/cloud credential mode separation, `imsk_` server-key
  user update/token issuance headers and routes, `imut.` dual-header client
  auth, and `syncProfile` `user.updated` refresh behavior.
- Cross-language SDK parity: `node sdks/test/cloud-sdk-parity.test.mjs` passes
  for all nine generated language transports, verifying cloud API/model files,
  cloud operations, `X-API-Key` server-auth support, `Access-Token`
  dual-token auth support, required cloud DTOs (`CloudUser`, `CloudToken`,
  `CloudSyncEvent`, `CloudConversation`, `CloudMessage`,
  `CloudConversationPreferences`), and server/client endpoint path coverage
  (`/cloud/users`, `/cloud/conversations`, `/cloud/usage`,
  `/cloud/client/me`, `/cloud/client/sync`,
  `/cloud/client/conversations`) in every generated language.
- SDKWork IAM facade tests also cover token-manager/provider mode and reject
  incomplete providers or credential-mode mixing before request dispatch.
  `CloudAppUserClient.syncProfile` walks sync pages with a bounded `maxPages`
  limit (default 10), detects `user.updated` across pages, reports `hasMore`,
  and refreshes the authoritative profile through `me`.
- Static API/SDK contract gates pass after the changes:
  `check-api-operation-patterns.mjs`, `check-api-response-envelope.mjs`,
  `check-pagination.mjs`, `check-tenant-isolation-sql.mjs`,
  `check-rust-crate-naming-standard.mjs` (0 errors), and
  `check-rust-manifest-standard.mjs` (0 errors),
  `check-rust-backend-composition.mjs` passed.
- Presence tests (`presence.rs` module tests in an isolated harness):
  8 passed, 0 failed, including the new bounded-cache/rehydration test.
- `node tests/contract/0047_im_cloud_usage_summary_index-indexes.contract.test.mjs`:
  passed.
- `node scripts/dev/sdkwork-im-database-framework-standard.test.mjs`: passed.
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .`: passed
  (`tenant isolation SQL standard ok (1 root(s) scanned)`).

### 2026-12-31 regression pass

Executed on 2026-12-31:

- `cargo test -p im-cloud-service --offline` (offline, PostgreSQL
  `sdkwork_ai_dev` profile): 15 integration tests passed, 0 failed, plus the
  library unit tests (4 passed). The
  `concurrent_direct_open_send_and_rotation_are_serialized` test runs four
  concurrent direct-conversation opens for one pair and asserts one
  conversation id, four concurrent same-`clientMsgId` sends and asserts one
  message id/sequence, one history row, and one `message_accepted` usage unit,
  and four concurrent credential rotations and asserts exactly one success,
  exactly one active credential, revoked old key, and working replacement key.
  The new `message_reply_summary_and_recall_authorization_are_consistent` test
  covers dangling reply rejection, valid reply linkage, inbox summary update on
  edit, summary clearing on recall of the latest message, older-message recall
  keeping the newer preview, and forbidden recall by an unrelated member of an
  already recalled message; the disabled-application lifecycle test now also
  asserts token issuance fails closed while the application is disabled.
  `user_management_events_write_scoped_audit_records` asserts the created,
  updated, token-issued, device-revoked, and session-revoked audit rows carry
  the exact tenant/organization/application/environment scope, action, actor
  kind/id, and target.
- Commercial delivery gates repaired and re-run:
  - `node scripts/dev/sdkwork-im-database-naming-standard.test.mjs`: passed.
    The table-registry derivation now replays `CREATE TABLE` / `DROP TABLE`
    lifecycle in baseline-plus-migration order, so tables retired by migration
    `0080` are not expected in the live registry, and the canonical table set is
    compared against live tables only.
  - `node scripts/dev/sdkwork-im-commercial-deployment-contract.test.mjs`:
    passed. The no-app/module-prefixed database alias assertion now excludes the
    canonical OEM binding field `SDKWORK_OEM_DATABASE_PROFILE_REF` (rendered
    from `oem.json.databaseProfileRef`) while still forbidding non-canonical
    application- and module-prefixed database aliases.
  - `pnpm install --lockfile-only --ignore-scripts` and
    `pnpm install --frozen-lockfile --lockfile-only --ignore-scripts`: passed
    after `pnpm-workspace.yaml` was synchronized with the workspace registry,
    the non-standard `link:` override for `@sdkwork/drive-pc-drive` was
    removed, and the workspace registry consumer overlay was repaired (added
    the missing `@sdkwork/mcp-app-sdk`, `sdkwork-drive-pc-file-preview`,
    `@sdkwork/comments-app-sdk`, `@sdkwork/agents-pc-agent-authoring`, and
    `@sdkwork/agents-backend-sdk` members and removed the invalid
    `.../src/index.ts` path entry). `agent.workflow.json` declares the added
    `sdkwork-comments` and `sdkwork-mcp` siblings and the rendered
    `.github/workflows/package.yml` dependency refs were synchronized with
    `align-github-workflows.mjs`; `check-dependency-list-completeness.mjs`
    passes.
  - `node ../sdkwork-specs/tools/check-i18n-standard.mjs --root .`: passed
    (8324 files scanned) after the chat i18n registry boundary file was renamed
    from `src/i18n/base.ts` to `src/i18n/registry.ts` and its imports/tests
    updated.
  - `node scripts/dev/sdkwork-im-pc-i18n.test.mjs`: passed.
  - `node scripts/dev/sdkwork-im-database-framework-standard.test.mjs`,
    `node scripts/dev/sdkwork-im-cloud-runtime-env-contract.test.mjs`,
    `node scripts/dev/sdkwork-im-deployment-security-posture.test.mjs`,
    `node scripts/dev/sdkwork-im-production-security-standard.test.mjs`,
    `node --test sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/tests/cloud-module.test.mjs`
    (3 passed), `node sdks/test/cloud-sdk-parity.test.mjs` (9 languages), and
    `node ../sdkwork-specs/tools/check-pagination.mjs --workspace .`: passed.
  - `check-api-operation-patterns.mjs --workspace .`,
    `check-api-response-envelope.mjs --workspace .`,
    `check-tenant-isolation-sql.mjs --root .`,
    `check-rust-crate-naming-standard.mjs --root .` (0 errors),
    `check-rust-manifest-standard.mjs --root .` (0 errors), and
    `check-workspace-member-protocol.mjs --root .`: passed.

### 2027-01-02 regression pass

Executed on 2027-01-02:

- `cargo test -p im-cloud-service --offline` (PostgreSQL `sdkwork_ai_dev`
  profile, isolated offline workspace with the same sources): **15 integration
  tests passed, 0 failed; 4 library unit tests passed, 0 failed**.
- Commercial delivery gate alignment after the OEM native-identity and
  multi-brand topology updates:
  - `scripts/dev/sdkwork-im-runtime-standard.test.mjs` and
    `scripts/dev/sdkwork-im-pc-sdk-integration.test.mjs` now derive the
    expected native application id from `sdkwork-specs/tools/oem-native-identity.mjs`
    (`com.sdkwork.im` and `com.sdkwork.im.pc`) instead of pinning the retired
    `com.sdkwork.chat.desktop` / `com.sdkwork.chatpc` literals.
  - `apps/sdkwork-im-flutter-mobile/config/host/flutter.development.example.json`
    now records the derived `com.sdkwork.im.mobile` bundle/application id,
    matching the Flutter manifest and Android `applicationId`.
  - `scripts/dev/sdkwork-im-web-domain-routing-standard.test.mjs` includes the
    `noaper.com` / `noaper.cn` brands (including the demo-edge ordering) and
    resolves the OEM-bound cloud profile application/gateway origins
    (`aidaxuesheng.com` / `api-<env>.aidaxuesheng.com`) while keeping the
    websocket-on-platform-edge assertion.
  - `scripts/dev/sdkwork-im-adaptive-web-topology.test.mjs` resolves the
    `cloud.development` dev-proxy `apiTargetOrigin` from the materialized
    profile's `SDKWORK_IM_APPLICATION_PUBLIC_HTTP_URL` (currently the OEM
    application entry `https://aidaxuesheng.com`).
  - `scripts/release/build-sdkwork-im-native-installer.mjs` macOS install
    layout now emits `launchctl load /Library/LaunchDaemons/com.sdkwork.im.plist`
    instead of the retired `com.sdkwork.chat.plist` unit path.
  - `apps/sdkwork-im-pc/packages/sdkwork-im-console-cloud/src/ConsoleCloud.tsx`
    quick-start snippet now sends the `imut.` user token in both
    `Authorization` and `Access-Token` headers for client endpoints (matching
    `ImCloudOpenApiResolver::resolve_dual_token`); a Bearer-only example was
    rejected as `401`.
- Re-run gates: `verify-repo.mjs --root .` passed;
  `audit-oem-native-identity.mjs --root . --strict` (0 errors, 0 warnings);
  `check-open-libs-standard.mjs --root .` ok; `check-tenant-isolation-sql`,
  `check-api-operation-patterns`, `check-api-response-envelope`,
  `check-pagination`, `check-i18n-standard` (8330 files),
  `check-app-performance-standard` (5 client roots),
  `check-app-performance-standard --recursive --check`, `check-pnpm-script-standard`,
  `check-agent-workflow-standard`, `check-dependency-list-completeness`,
  `materialize-topology-env --check` all passed. Cloud components: database
  naming/framework standards, commercial deployment contract, component-spec
  consistency, APIs authority, OpenAPI route coverage, cloud runtime env
  contract, deployment security posture, production security standard,
  multi-tenant isolation contract (716 Rust files, 0 gaps), cloud SDK module
  tests (3 passed), 9-language SDK parity, PC/H5/Flutter architecture standards,
  commercial readiness test (20 passed) all passed.

## 7. Follow-Up Roadmap (Not Required For This Change)

- Evaluate declarative partitioning for the highest-volume log tables
  (`im_cloud_user_events`, `im_cloud_usage_records`, audit) by time once
  retention windows are fixed.
- Add a per-tenant quota/rate-limit policy backed by Redis for cross-replica
  admission control at extreme fan-out.
- Add SQL-level statement-count assertions (or integration plan checks) for the
  hot cloud paths in a dedicated performance environment.
