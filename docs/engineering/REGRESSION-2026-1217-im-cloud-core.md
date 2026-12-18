# Regression Evidence: IM Cloud Core (2026-12-17)

Status: evidence
Owner: `im-platform`
Scope: [ADR-20261217](../architecture/decisions/ADR-20261217-im-cloud-application-scope.md),
[REQ-2026-1217](../product/requirements/REQ-2026-1217-im-cloud-multi-tenant.md)

## Delivered Surface

| Artifact | What changed |
| --- | --- |
| `database/migrations/postgres/0013_im_cloud_core.up.sql` | 16 `im_cloud_*` tables for applications, environments, credentials, users, devices, sessions, conversations, members, preferences, counters, messages, read cursors, sync events, usage, audit |
| `services/im-cloud-service` | Application-scoped cloud domain service and PostgreSQL store; typed `CloudError`; IM user token minting/verification; server key hashing/verification; conversations, messages, membership, read cursors, sync events, usage, audit |
| `crates/sdkwork-routes-im-cloud-open-api` | 33 operations under `/im/v3/api/cloud/**`, server key (`X-API-Key: imsk_...`) and application-user token (`Authorization` + `Access-Token` pair) resolver |
| `crates/sdkwork-routes-im-cloud-backend-api` | 14 console operations under `/backend/v3/api/admin/cloud/**`, SDKWork IAM dual-token protected |
| `apis/open-api/im/sdkwork-im-im.openapi.yaml` | Cloud Open API contract (26 paths / 33 operations) with pagination, envelopes, and API_SPEC int64-string fields |
| `apis/backend-api/communication/sdkwork-im-backend-api.openapi.yaml` | Cloud console contract (9 paths / 14 operations) |
| `sdks/sdkwork-im-sdk`, `sdks/sdkwork-im-backend-sdk` | Regenerated via the canonical SDK generator; cloud operations and models included; family verification passed |
| `crates/sdkwork-im-web-bootstrap` | Generic canonical interceptor wrapper for an application-owned request-context resolver |
| `crates/sdkwork-api-im-assembly` | Cloud service and route crates mounted and included in the route manifest |
| `docs/` | Cloud PRD copy, ADR, REQ, architecture update, generated API/DB inventories |

## Behavioural Regression

### Domain integration tests (`cargo test -p im-cloud-service`)

6 tests passed (PostgreSQL-backed, random tenant per test):

- `application_lifecycle_environments_and_credentials_are_scoped`
  - application create/list/get/update/disable; three environments;
  - unique app key per scope; server key resolves app + environment;
  - client key rejected by server verification; list never exposes the secret;
  - rotation revokes the old key; revocation is immediate; foreign tenant cannot read.
- `application_users_tokens_devices_and_sessions_fail_closed`
  - app users are scoped by app/environment; same business id allowed in another app;
  - token is bound to session/device; device revocation kills its sessions;
  - session revocation is independent; disabled user cannot get/keep a token;
  - tampered token fails; token from another app resolves to that app only.
- `direct_conversation_messages_idempotency_unread_and_sync`
  - direct conversation is reused per peer pair; sender cannot create a self chat;
  - message retry with the same `clientMsgId` returns the original message/sequence;
  - unread count from read cursor; mark-read reduces it;
  - inbox, message history (int64 seq), per-user sync events, pin/mute/hide;
  - recall hides payload and emits a sync event;
  - usage counts one accepted message for the retried send.
- `group_membership_rules_and_role_enforcement`
  - client cannot forge another owner; member cannot add members or edit metadata;
  - owner promotes admin; admin can add; admin cannot remove admin/owner;
  - owner cannot leave without transfer/dissolve; transfer then leave; owner dissolve.
- `application_and_environment_isolation_is_strict`
  - same user id in two apps/environments stays separate;
  - a conversation id from app A is invisible in app B and in another environment;
  - usage is scope-isolated.
- `user_updates_validation_and_list_cursor`
  - keyset cursor pagination; update profile/tags; invalid ids/status rejected;
  - deactivated user cannot receive a token; past credential expiry rejected.

### HTTP integration test (`cargo test -p sdkwork-routes-im-cloud-open-api --test http_cloud_test`)

1 test passed through the real SDKWork web interceptor pipeline:

- server key creates a user → `201` + `data.item`;
- list → `data.items` + `data.pageInfo`; retrieve → `data.item`;
- token issuance → `201`; client `me` resolves the token;
- direct conversation creation → `201`; sending a message → `201`;
- history/inbox list shapes; mark-read → `data.accepted`; recall → `data.accepted`;
- server key on client endpoint → `403`; user token on server endpoint → `403`;
- unknown key → `401` with numeric problem code;
- device revoke → `204` without body; revoked session fails closed; second device stays valid;
- usage summary → `data.item`.

## Static / Contract Gates

Passing after the change:

- `node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .`
- `node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .`
- `node ../sdkwork-specs/tools/check-pagination.mjs --workspace .`
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .`
- `node ../sdkwork-specs/tools/check-rust-crate-naming-standard.mjs --root .`
- `node ../sdkwork-specs/tools/check-rust-manifest-standard.mjs --root .`
- `node ../sdkwork-specs/tools/check-rust-backend-composition.mjs --root .`
- `pnpm db:validate`
- `pnpm db:contract:check`
- `pnpm test:component-spec-consistency`
- `pnpm test:apis-authority-standard`
- `pnpm test:sdkwork-workspace-structure-standard`
- `pnpm test:web-framework-standard`
- `pnpm test:web-backend-standard`
- `pnpm test:database-framework-standard`
- `pnpm test:runtime-standard`
- `pnpm test:tenant-isolation-standard` (0 isolation gaps)
- `pnpm test:normalized-im-authority-standard`
- `node docs/sites/scripts/generate-contract-inventories.mjs --check`
- `pnpm test:governed-docs-encoding`
- `pnpm test:architecture-docs-encoding`
- `pnpm test:docs-strip-damage`
- `pnpm test:sdkwork-im-open-api-route-coverage`
- `pnpm sdk:ensure:im-generated-transport`
- `node sdks/sdkwork-im-sdk/bin/generate-sdk.mjs` (family verification passed)
- `node sdks/sdkwork-im-backend-sdk/bin/generate-sdk.mjs` (family verification passed)

### Crate compile checks (WSL Rust 1.99.1)

- `cargo check -p im-cloud-service`
- `cargo check -p sdkwork-routes-im-cloud-open-api -p sdkwork-routes-im-cloud-backend-api`
- `cargo test -p im-cloud-service`
- `cargo test -p sdkwork-routes-im-cloud-open-api --test http_cloud_test`

Local database used by tests: `config/host/postgres.env` values (PostgreSQL
127.0.0.1:5432, `sdkwork_ai_dev`); tests use random tenant ids and the 0013
migration is idempotent.

## Console And Deployment Follow-up (2026-12-17, round 2)

- Added `@sdkwork/im-console-cloud`, a console feature package using the
  generated `@sdkwork/im-backend-sdk` through
  `getImBackendSdkClientWithSession` (`@sdkwork/im-pc-core`). The page manages
  applications, environments, credentials (create/rotate/revoke with a
  one-time secret banner), application users, and usage.
- Registered the page in `ConsoleLayout` navigation as `/console/cloud`
  (`nav.cloud` zh-CN/en-US) and in `src/bootstrap/routes.tsx`.
- `POST /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/rotate`
  now returns the one-time new secret together with `accepted`, `resourceId`,
  `status`, and `credential` (new OpenAPI schema `CloudCredentialRotation`,
  backend SDK regenerated).
- `deployments/kubernetes/cloud/configmaps-and-secrets.yaml` sets
  `SDKWORK_DATABASE_AUTO_MIGRATE: "true"` in the shared database secret so the
  baseline-plus-migrations IM database lifecycle applies migration 0013 when
  the process installs its shared pool.
- PC lint was run with `pnpm --dir apps/sdkwork-im-pc lint`; the new
  console-cloud and SDK-client files report no type errors. The PC-wide
  typecheck still fails only on pre-existing sibling-repo type errors.
- Passing gates after the follow-up: `test:component-spec-consistency`,
  `test:sdkwork-workspace-structure-standard`, `test:kubernetes-release-materializer`,
  `test:cloud-image-build-contract`, `test:deployment-security-posture`,
  `test:cloud-runtime-env-contract`, `test:single-http-ingress`.

Still failing from the baseline / environment (unrelated):
`test:commercial-deployment-contract` (standalone.production env alias assertion),
`test:sdkwork-im-pc-sdk-integration` and `test:database-naming-standard`
(@sdkwork/iam-app-sdk Vite facade resolution),
`test:sdkwork-im-pc-architecture-standard` (pre-existing `@sdkwork/course-pc-console`
hoist in the app root).

### Message Lifecycle And Baseline Fix (round 3)

- Added `edit_message_sync` / `cloudClient.messages.update`
  (`PATCH /im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}`):
  only the original user sender may edit, only within 15 minutes, and the message
  type is immutable. Editing sets `status: edited`, `editedAt`, updates payload,
  and emits a `message.edited` user sync event. Covered by both the service
  integration test and the HTTP pipeline test.
- Added `0013_im_cloud_core.down.sql` (paired down migration). After this and the
  Vite IAM/IM SDK facade entry alignment, `test:database-naming-standard` now passes.
- `test:sdkwork-im-pc-sdk-integration` still fails on a pre-existing RTC SDK alias
  portability assertion unrelated to the cloud work.

## Known Issues Not Caused by This Change

The following were already failing before the refactor and remain open:

- `pnpm test:database-naming-standard` — `apps/sdkwork-im-pc` Vite config does
  not resolve `@sdkwork/iam-app-sdk` through the composed facade source entry.
- `pnpm test:im-member-capability-alignment` — standalone gateway IAM bootstrap
  assertion (pre-existing).
- `pnpm check:app-composition` — i18n source directory locale naming,
  `pnpm-workspace.yaml` drift vs the workspace registry, and stale
  `node_modules.__stale__donor_*` paths.
- `cargo check -p sdkwork-api-im-assembly` is blocked by an unrelated sibling
  `sdkwork-mail-service-host` error (`find_active_space` missing on
  `SqlUploaderStore`). The new cloud crates themselves compile.

## Remaining Product Scope (tracked by REQ-2026-1217 / goal tree)

The V1.0 cloud core above is implemented. Still to deliver for the full PRD:

- developer console pages (applications, environments, credentials, users,
  usage) wired to the generated backend SDK and sdkwork-space components;
- runtime decommissioning of legacy organisation-chat routes from the cloud
  public API composition;
- friends/blacklist, push delivery providers/records, webhook management,
  content moderation/sensitive words/reports, chat rooms/channels, billing
  plans/orders/invoices, RTC and Agent surfaces;
- cloud deployment profile verification and migration execution in the deploy
  pipeline;
- broader end-to-end/browser regression of the console.
