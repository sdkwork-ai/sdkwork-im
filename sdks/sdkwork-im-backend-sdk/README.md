# SDKWork IM Backend SDK

`sdkwork-im-backend-sdk` is the `/backend/v3/api` SDK family for backend management, operator,
control-plane, admin-console, and service-side Sdkwork IM integration.

It is intentionally separate from both public IM and app-development SDKs:

- `sdkwork-im-sdk` targets `/im/v3/api`.
- `sdkwork-im-app-sdk` targets `/app/v3/api`.
- `sdkwork-im-backend-sdk` targets `/backend/v3/api`.
- `sdkwork-im-backend-sdk` depends on `sdkwork-iam-backend-sdk` for appbase backend
  management capability and must not regenerate appbase-owned backend routes.

Control-plane and admin are modules in this workspace, not separate SDK families. The backend
authority explicitly owns:

- `/backend/v3/api/ops/*`
- `/backend/v3/api/audit/*`
- `/backend/v3/api/automation/*`
- `/backend/v3/api/control/*`
- `/backend/v3/api/admin/*`

Identity, token refresh, account, tenant, and organization context are supplied by the upstream
platform. This SDK only consumes propagated backend context and does not expose login or client
client-route lifecycle APIs.

## SDK Dependency Contract

The backend SDK is the Sdkwork IM backend/operator composition point, but its generated transport
remains scoped to Sdkwork IM-owned `/backend/v3/api` routes only.

- `sdkwork-iam-backend-sdk` remains the owner of appbase `/backend/v3/api` backend management
  capability.
- `sdkwork-im-backend-sdk` owns Sdkwork IM backend modules such as ops, audit, automation,
  protocol control, and admin API key management.
- Generated backend transport must not import, vendor, or regenerate
  `sdkwork-iam-backend-sdk`; consumers compose the appbase backend SDK at the backend SDK
  boundary.

Machine-readable contract fields:

| Field | `sdkwork-iam-backend-sdk` |
| --- | --- |
| `sdkDependencies[].workspace` | `sdkwork-iam-backend-sdk` |
| `sdkDependencies[].role` | `appbase-backend-management-capability` |
| `sdkDependencies[].required` | `true` |
| `sdkDependencies[].dependencyMode` | `consumer-sdk` |
| `sdkDependencies[].apiPrefix` | `/backend/v3/api` |
| `sdkDependencies[].generatedTransportImportPolicy` | `forbidden` |

Package-level dependency names:

| Language | Appbase backend SDK dependency |
| --- | --- |
| TypeScript | `@sdkwork/iam-backend-sdk` |
| Flutter | `sdkwork_iam_backend_sdk` |
| Rust | `sdkwork-iam-backend-sdk` |
| Java | `com.sdkwork:sdkwork-iam-backend-sdk` |
| C# | `SDKWork.Appbase.BackendSdk` |
| Swift | `sdkwork-iam-backend-sdk` |
| Kotlin | `com.sdkwork:sdkwork-iam-backend-sdk` |
| Go | `github.com/sdkwork/sdkwork-iam-backend-sdk` |
| Python | `sdkwork-iam-backend-sdk` |

## Contract Files

- `openapi/sdkwork-im-backend-api.openapi.yaml`
  Authority OpenAPI 3.x contract for `/backend/v3/api`.
- `openapi/sdkwork-im-backend-api.sdkgen.yaml`
  Generator-compatible derived input.

## Generation

Primary Node entrypoint:

```powershell
node .\bin\generate-sdk.mjs --language typescript
```

PowerShell:

```powershell
.\bin\generate-sdk.ps1 -Languages typescript
```

Bash:

```bash
./bin/generate-sdk.sh --language typescript
```

Defaults:

- base URL: `http://127.0.0.1:18079`
- schema URL: `/backend/v3/openapi.json`
- API prefix: `/backend/v3/api`
- SDK name: `sdkwork-im-backend-sdk`
- SDK target/type: `backend`
- standard profile: `sdkwork-v3`

Generated output is written under language-specific `sdkwork-im-backend-sdk-*` directories. Do not
edit generated output by hand.

## Flutter Layered Boundary

Flutter keeps both generated and manual-owned layers:

- generated transport package:
  `sdkwork-im-backend-sdk-flutter/generated/server-openapi` (`im_backend_api_generated`)
- consumer-facing composed package:
  `sdkwork-im-backend-sdk-flutter/composed` (`im_backend_sdk`)

The composed package re-exports generated transport and provides `ImBackendSdkClient` plus semantic
modules (`ops`, `audit`, `automation`, `control`, `admin`). Keep HTTP transport ownership in
generated output and place manual ergonomics only in `composed`.

The repository-wide boundary materialization command is:

```powershell
node ..\materialize-im-v3-openapi-boundaries.mjs
```

Run it before generation when control-plane, admin, app-business, or backend grouping changes. It
consolidates control/admin authority into this workspace and keeps non-management HTTP APIs in the
app SDK family.

## Verification

```powershell
node .\bin\verify-sdk.mjs
```

The verifier checks the `/backend/v3/api` OpenAPI surface, dual-token `AuthToken` and `AccessToken`
security, problem-detail errors, generated language manifests, TypeScript
`SdkworkImBackendClient` plus `SdkworkBackendClient` compatibility alias surface parity, and
Flutter composed workspace presence/contracts.

## Release Snapshot Boundary

This workspace inherits the current SDK release snapshot from
`artifacts/releases/wave-d-2026-04-08/sdk-release-catalog.json`.

- `state = template_only_pending_generation`
- `generationStatus = generated`
- `releaseStatus = not_published`
- `plannedVersion = null`
- `versionStatus = version_unassigned_pending_freeze`
- `versionDecisionSourcePath = null`

## SDKWork Documentation Contract

Domain: communication
Capability: im
Package type: sdk-family
Status: standardizing

### Public API

Public exports are declared in `specs/component.spec.json` under `contracts.publicExports`.

### Required SDK Surface

- `SdkworkImBackendClient`
- `SdkworkBackendClient`

### Configuration

Configuration keys and runtime entrypoints are declared in `specs/component.spec.json`.

### SaaS/Private/Local Behavior

This module follows the canonical standards linked from `specs/component.spec.json`, including deployment and runtime configuration rules where applicable.

### Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module.

### Extension Points

Extension points are limited to declared public exports, runtime entrypoints, SDK clients, events, and config keys.

### Verification

- `node apps/scripts/validate-component-specs.mjs --apps-root apps --json`

### Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=b690978b4318bdfe2d22ba4779923cc92587e4291d79e568ca6cab7a713d4ad6 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork IM Backend API SDK |
| SDK family | `sdkwork-im-backend-sdk` |
| SDK owner | `sdkwork-im` |
| API authority | `sdkwork-im.backend` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | api-key-or-dual-token, dual-token |
| Primary client | `SdkworkImBackendClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `ops.health` | `retrieve` | `GET /backend/v3/api/ops/health` | api-key-or-dual-token | `ops.health.retrieve` | Retrieve ops health |
| `ops.cluster` | `retrieve` | `GET /backend/v3/api/ops/cluster` | api-key-or-dual-token | `ops.cluster.retrieve` | Retrieve cluster state |
| `ops.lag` | `retrieve` | `GET /backend/v3/api/ops/lag` | api-key-or-dual-token | `ops.lag.retrieve` | Retrieve operational lag |
| `ops.runtimeDir` | `retrieve` | `GET /backend/v3/api/ops/runtime_dir` | api-key-or-dual-token | `ops.runtimeDir.retrieve` | Inspect runtime directory |
| `ops.providerBindings` | `list` | `GET /backend/v3/api/ops/provider_bindings` | api-key-or-dual-token | `ops.providerBindings.list` | List provider bindings |
| `ops.providerBindings.drift` | `retrieve` | `GET /backend/v3/api/ops/provider_bindings/drift` | api-key-or-dual-token | `ops.providerBindings.drift.retrieve` | Retrieve provider binding drift |
| `ops.diagnostics` | `retrieve` | `GET /backend/v3/api/ops/diagnostics` | api-key-or-dual-token | `ops.diagnostics.retrieve` | Retrieve diagnostics |
| `ops.replayStatus` | `retrieve` | `GET /backend/v3/api/ops/replay_status` | api-key-or-dual-token | `ops.replayStatus.retrieve` | Retrieve commit-journal replay status |
| `ops.retention` | `purge` | `POST /backend/v3/api/ops/retention/purge` | api-key-or-dual-token | `ops.retention.purge` | Purge expired retention batches |
| `audit.records` | `list` | `GET /backend/v3/api/audit/records` | api-key-or-dual-token | `audit.records.list` | List audit records |
| `audit.records` | `create` | `POST /backend/v3/api/audit/records` | api-key-or-dual-token | `audit.records.create` | Record an audit anchor |
| `audit.export` | `retrieve` | `GET /backend/v3/api/audit/export` | api-key-or-dual-token | `audit.export.retrieve` | Export the audit ledger |
| `audit.verify` | `retrieve` | `GET /backend/v3/api/audit/verify` | api-key-or-dual-token | `audit.verify.retrieve` | Verify audit chain integrity |
| `automation.governance` | `retrieve` | `GET /backend/v3/api/automation/governance` | api-key-or-dual-token | `automation.governance.retrieve` | Retrieve automation governance |
| `control.nodes` | `activate` | `POST /backend/v3/api/control/nodes/{nodeId}/activate` | api-key-or-dual-token | `control.nodes.activate` | Activate a realtime node and clear drain state. |
| `control.nodes` | `drain` | `POST /backend/v3/api/control/nodes/{nodeId}/drain` | api-key-or-dual-token | `control.nodes.drain` | Mark a realtime node as draining. |
| `control.nodes.routes` | `migrate` | `POST /backend/v3/api/control/nodes/{nodeId}/routes/migrate` | api-key-or-dual-token | `control.nodes.routes.migrate` | Migrate owned routes from the source node to the target node. |
| `control.protocolGovernance` | `retrieve` | `GET /backend/v3/api/control/protocol_governance` | api-key-or-dual-token | `control.protocolGovernance.retrieve` | Read the control-plane protocol governance snapshot. |
| `control.protocolRegistry` | `retrieve` | `GET /backend/v3/api/control/protocol_registry` | api-key-or-dual-token | `control.protocolRegistry.retrieve` | Read the control-plane protocol registry snapshot. |
| `control.providerPolicies` | `list` | `GET /backend/v3/api/control/provider_policies` | api-key-or-dual-token | `control.providerPolicies.list` | Read provider policy history. |
| `control.providerPolicies.diff` | `list` | `GET /backend/v3/api/control/provider_policies/diff` | api-key-or-dual-token | `control.providerPolicies.diff.list` | Read provider policy diff between two versions. |
| `control.providerPolicies` | `preview` | `POST /backend/v3/api/control/provider_policies/preview` | api-key-or-dual-token | `control.providerPolicies.preview` | Preview the effective provider policy result before commit. |
| `control.providerPolicies` | `rollback` | `POST /backend/v3/api/control/provider_policies/rollback` | api-key-or-dual-token | `control.providerPolicies.rollback` | Rollback provider policy history to a target version. |
| `control.providerRegistry` | `retrieve` | `GET /backend/v3/api/control/provider_registry` | api-key-or-dual-token | `control.providerRegistry.retrieve` | Read the provider registry snapshot. |
| `control.providerBindings` | `list` | `GET /backend/v3/api/control/provider_bindings` | api-key-or-dual-token | `control.providerBindings.list` | Read effective provider bindings. |
| `control.providerBindings` | `create` | `POST /backend/v3/api/control/provider_bindings` | api-key-or-dual-token | `control.providerBindings.create` | Upsert a provider binding policy. |
| `control.social.directChats.bindings` | `create` | `POST /backend/v3/api/control/social/direct_chats/bindings` | api-key-or-dual-token | `control.social.directChats.bindings.create` | Bind a direct chat to a conversation. |
| `control.social.directChats` | `retrieve` | `GET /backend/v3/api/control/social/direct_chats/{directChatId}` | api-key-or-dual-token | `control.social.directChats.retrieve` | Read a direct chat snapshot. |
| `control.social.externalConnections` | `create` | `POST /backend/v3/api/control/social/external_connections` | api-key-or-dual-token | `control.social.externalConnections.create` | Establish an external collaboration connection. |
| `control.social.externalConnections` | `retrieve` | `GET /backend/v3/api/control/social/external_connections/{connectionId}` | api-key-or-dual-token | `control.social.externalConnections.retrieve` | Read an external connection snapshot. |
| `control.social.externalMemberLinks` | `create` | `POST /backend/v3/api/control/social/external_member_links` | api-key-or-dual-token | `control.social.externalMemberLinks.create` | Bind an external member link. |
| `control.social.externalMemberLinks` | `retrieve` | `GET /backend/v3/api/control/social/external_member_links/{linkId}` | api-key-or-dual-token | `control.social.externalMemberLinks.retrieve` | Read an external member link snapshot. |
| `control.social.friendRequests` | `list` | `GET /backend/v3/api/control/social/friend_requests` | api-key-or-dual-token | `control.social.friendRequests.list` | List friend requests for a user. |
| `control.social.friendRequests` | `create` | `POST /backend/v3/api/control/social/friend_requests` | api-key-or-dual-token | `control.social.friendRequests.create` | Submit a friend request event. |
| `control.social.friendRequests` | `retrieve` | `GET /backend/v3/api/control/social/friend_requests/{requestId}` | api-key-or-dual-token | `control.social.friendRequests.retrieve` | Read a friend request snapshot. |
| `control.social.friendRequests` | `accept` | `POST /backend/v3/api/control/social/friend_requests/{requestId}/accept` | api-key-or-dual-token | `control.social.friendRequests.accept` | Accept a friend request. |
| `control.social.friendRequests` | `decline` | `POST /backend/v3/api/control/social/friend_requests/{requestId}/decline` | api-key-or-dual-token | `control.social.friendRequests.decline` | Decline a friend request. |
| `control.social.friendRequests` | `cancel` | `POST /backend/v3/api/control/social/friend_requests/{requestId}/cancel` | api-key-or-dual-token | `control.social.friendRequests.cancel` | Cancel a friend request. |
| `control.social.friendships` | `create` | `POST /backend/v3/api/control/social/friendships` | api-key-or-dual-token | `control.social.friendships.create` | Activate a friendship event. |
| `control.social.friendships` | `retrieve` | `GET /backend/v3/api/control/social/friendships/{friendshipId}` | api-key-or-dual-token | `control.social.friendships.retrieve` | Read a friendship snapshot. |
| `control.social.friendships` | `remove` | `POST /backend/v3/api/control/social/friendships/{friendshipId}/remove` | api-key-or-dual-token | `control.social.friendships.remove` | Remove a friendship. |
| `control.social.runtime.claimPendingSharedChannelSyncTargeted` | `create` | `POST /backend/v3/api/control/social/runtime/claim_pending_shared_channel_sync_targeted` | api-key-or-dual-token | `control.social.runtime.claimPendingSharedChannelSyncTargeted.create` | Claim selected pending shared-channel sync entries. |
| `control.social.runtime.deadLetterSharedChannelSync` | `list` | `GET /backend/v3/api/control/social/runtime/dead_letter_shared_channel_sync` | api-key-or-dual-token | `control.social.runtime.deadLetterSharedChannelSync.list` | Read the dead-letter shared-channel sync queue. |
| `control.social.runtime.deliveredSharedChannelSync` | `list` | `GET /backend/v3/api/control/social/runtime/delivered_shared_channel_sync` | api-key-or-dual-token | `control.social.runtime.deliveredSharedChannelSync.list` | Read the delivered shared-channel sync ledger. |
| `control.social.runtime.deliveryStateSharedChannelSync` | `list` | `GET /backend/v3/api/control/social/runtime/delivery_state_shared_channel_sync` | api-key-or-dual-token | `control.social.runtime.deliveryStateSharedChannelSync.list` | Read merged shared-channel sync delivery state. |
| `control.social.runtime.pendingSharedChannelSync` | `list` | `GET /backend/v3/api/control/social/runtime/pending_shared_channel_sync` | api-key-or-dual-token | `control.social.runtime.pendingSharedChannelSync.list` | Read the pending shared-channel sync queue. |
| `control.social.runtime.reclaimStalePendingSharedChannelSync` | `create` | `POST /backend/v3/api/control/social/runtime/reclaim_stale_pending_shared_channel_sync` | api-key-or-dual-token | `control.social.runtime.reclaimStalePendingSharedChannelSync.create` | Reclaim stale shared-channel sync pending ownership. |
| `control.social.runtime.releasePendingSharedChannelSyncTargeted` | `create` | `POST /backend/v3/api/control/social/runtime/release_pending_shared_channel_sync_targeted` | api-key-or-dual-token | `control.social.runtime.releasePendingSharedChannelSyncTargeted.create` | Release selected pending shared-channel sync entries. |
| `control.social.runtime.repairDerivedSnapshot` | `create` | `POST /backend/v3/api/control/social/runtime/repair_derived_snapshot` | api-key-or-dual-token | `control.social.runtime.repairDerivedSnapshot.create` | Repair the persisted social runtime derived snapshot. |
| `control.social.runtime.repairSharedChannelSync` | `create` | `POST /backend/v3/api/control/social/runtime/repair_shared_channel_sync` | api-key-or-dual-token | `control.social.runtime.repairSharedChannelSync.create` | Repair shared-channel sync backlog state. |
| `control.social.runtime.republishPendingSharedChannelSyncTargeted` | `create` | `POST /backend/v3/api/control/social/runtime/republish_pending_shared_channel_sync_targeted` | api-key-or-dual-token | `control.social.runtime.republishPendingSharedChannelSyncTargeted.create` | Republish selected pending shared-channel sync entries. |
| `control.social.runtime.requeueDeadLetterSharedChannelSync` | `create` | `POST /backend/v3/api/control/social/runtime/requeue_dead_letter_shared_channel_sync` | api-key-or-dual-token | `control.social.runtime.requeueDeadLetterSharedChannelSync.create` | Requeue all dead-letter shared-channel sync entries. |
| `control.social.runtime.requeueDeadLetterSharedChannelSyncTargeted` | `create` | `POST /backend/v3/api/control/social/runtime/requeue_dead_letter_shared_channel_sync_targeted` | api-key-or-dual-token | `control.social.runtime.requeueDeadLetterSharedChannelSyncTargeted.create` | Requeue selected dead-letter shared-channel sync entries. |
| `control.social.runtime.takeoverPendingSharedChannelSyncTargeted` | `create` | `POST /backend/v3/api/control/social/runtime/takeover_pending_shared_channel_sync_targeted` | api-key-or-dual-token | `control.social.runtime.takeoverPendingSharedChannelSyncTargeted.create` | Take over selected pending shared-channel sync entries. |
| `control.social.sharedChannelPolicies` | `create` | `POST /backend/v3/api/control/social/shared_channel_policies` | api-key-or-dual-token | `control.social.sharedChannelPolicies.create` | Apply a shared-channel policy. |
| `control.social.sharedChannelPolicies` | `retrieve` | `GET /backend/v3/api/control/social/shared_channel_policies/{policyId}` | api-key-or-dual-token | `control.social.sharedChannelPolicies.retrieve` | Read a shared-channel policy snapshot. |
| `control.social.userBlocks` | `create` | `POST /backend/v3/api/control/social/user_blocks` | api-key-or-dual-token | `control.social.userBlocks.create` | Block a user in the social graph. |
| `control.social.userBlocks` | `retrieve` | `GET /backend/v3/api/control/social/user_blocks/{blockId}` | api-key-or-dual-token | `control.social.userBlocks.retrieve` | Read a user block snapshot. |
| `cloud.cloudBackend.applications` | `list` | `GET /backend/v3/api/admin/cloud/applications` | dual-token | `cloud.cloudBackend.applications.list` | List tenant applications |
| `cloud.cloudBackend.applications` | `create` | `POST /backend/v3/api/admin/cloud/applications` | dual-token | `cloud.cloudBackend.applications.create` | Create an IM application |
| `cloud.cloudBackend.applications` | `retrieve` | `GET /backend/v3/api/admin/cloud/applications/{applicationId}` | dual-token | `cloud.cloudBackend.applications.retrieve` | Retrieve an IM application |
| `cloud.cloudBackend.applications` | `update` | `PATCH /backend/v3/api/admin/cloud/applications/{applicationId}` | dual-token | `cloud.cloudBackend.applications.update` | Update an IM application |
| `cloud.cloudBackend.environments` | `list` | `GET /backend/v3/api/admin/cloud/applications/{applicationId}/environments` | dual-token | `cloud.cloudBackend.environments.list` | List application environments |
| `cloud.cloudBackend.credentials` | `list` | `GET /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials` | dual-token | `cloud.cloudBackend.credentials.list` | List environment credentials (masked) |
| `cloud.cloudBackend.credentials` | `create` | `POST /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials` | dual-token | `cloud.cloudBackend.credentials.create` | Create a client credential or server key |
| `cloud.cloudBackend.credentials` | `revoke` | `POST /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/revoke` | dual-token | `cloud.cloudBackend.credentials.revoke` | Revoke an environment credential |
| `cloud.cloudBackend.credentials` | `rotate` | `POST /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/rotate` | dual-token | `cloud.cloudBackend.credentials.rotate` | Rotate an environment credential |
| `cloud.cloudBackend.users` | `list` | `GET /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users` | dual-token | `cloud.cloudBackend.users.list` | List environment application users |
| `cloud.cloudBackend.users` | `create` | `POST /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users` | dual-token | `cloud.cloudBackend.users.create` | Create an environment application user |
| `cloud.cloudBackend.users` | `retrieve` | `GET /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users/{userId}` | dual-token | `cloud.cloudBackend.users.retrieve` | Retrieve an environment application user |
| `cloud.cloudBackend.users` | `update` | `PATCH /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users/{userId}` | dual-token | `cloud.cloudBackend.users.update` | Update an environment application user |
| `cloud.cloudBackend.usage` | `retrieve` | `GET /backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/usage` | dual-token | `cloud.cloudBackend.usage.retrieve` | Retrieve environment usage for a calendar month |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/im-backend-sdk` | `npm install @sdkwork/im-backend-sdk` | `sdkwork-im-backend-sdk-typescript` | materialized |
| Python | `sdkwork-im-backend-sdk` | `pip install sdkwork-im-backend-sdk` | `sdkwork-im-backend-sdk-python` | materialized |
| Go | `github.com/sdkwork/sdkwork-im-backend-sdk` | `go get github.com/sdkwork/sdkwork-im-backend-sdk` | `sdkwork-im-backend-sdk-go` | materialized |
| Java | `com.sdkwork:sdkwork-im-backend-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-im-backend-sdk:LATEST` | `sdkwork-im-backend-sdk-java` | materialized |
| Kotlin | `com.sdkwork:sdkwork-im-backend-sdk` | `implementation("com.sdkwork:sdkwork-im-backend-sdk:LATEST")` | `sdkwork-im-backend-sdk-kotlin` | materialized |
| Rust | `sdkwork-im-backend-sdk` | `cargo add sdkwork-im-backend-sdk` | `sdkwork-im-backend-sdk-rust` | materialized |
| C# | `Sdkwork.Im.BackendApi.Generated` | `dotnet add package Sdkwork.Im.BackendApi.Generated` | `sdkwork-im-backend-sdk-csharp` | materialized |
| Swift | `ImBackendApiGenerated` | `# Add package dependency: ImBackendApiGenerated` | `sdkwork-im-backend-sdk-swift` | materialized |
| Flutter | `sdkwork_im_backend_sdk` | `flutter pub add sdkwork_im_backend_sdk` | `sdkwork-im-backend-sdk-flutter` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-management-capability | `-` | `/backend/v3/api` | csharp: SDKWork.Appbase.BackendSdk; flutter: sdkwork_iam_backend_sdk; go: github.com/sdkwork/sdkwork-iam-backend-sdk; java: com.sdkwork:sdkwork-iam-backend-s... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [im-backend-sdk-integration/SKILL.md](skills/im-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-im-backend-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-python/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-go/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-java/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-kotlin/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-rust/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-csharp/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-swift/generated/server-openapi/README.md`, `sdkwork-im-backend-sdk-flutter/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-im-backend-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
