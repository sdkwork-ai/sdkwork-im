# SDKWork IM App SDK

`sdkwork-im-app-sdk` is the `/app/v3/api` SDK family for developers building instant messaging
applications on top of Sdkwork IM.

This workspace is intentionally separate from `sdkwork-im-sdk`:

- `sdkwork-im-sdk` targets the IM open-platform contract exported at `/im/v3/openapi.json`.
- `sdkwork-im-app-sdk` targets the app-development contract exported at `/app/v3/openapi.json`.
- `sdkwork-im-app-sdk` depends on `sdkwork-iam-app-sdk` for appbase identity, session, IAM,
  verification, and QR auth capability.
- `sdkwork-im-app-sdk` depends on `sdkwork-im-sdk` for standardized IM capability and on
  `sdkwork-rtc-sdk` for provider-standard RTC runtime capability.
- `sdkwork-im-app-sdk` depends on `sdkwork-aiot-app-sdk` for AIoT device, twin, command, and event
  capability.
- `sdkwork-im-app-sdk` ownsIdentityLifecycle: false. It consumes appbase identity/session context
  through the appbase SDK and must not regenerate appbase-owned app routes.

## SDK Dependency Contract

The app SDK is the application-facing composition point, but its generated transport remains scoped
to `/app/v3/api` only.

- `sdkwork-iam-app-sdk` remains the owner of appbase `/app/v3/api` identity/session/IAM,
  verification, runtime policy, and QR auth routes.
- `sdkwork-im-sdk` remains the owner of `/im/v3/api` standardized IM routes, realtime adapters, and
  semantic IM modules.
- `sdkwork-aiot-app-sdk` remains the owner of `/app/v3/api/iot` device catalog, twin, command, and
  device event routes.
- `sdkwork-rtc-sdk` remains the owner of provider-standard RTC runtime contracts, provider catalogs,
  and runtime bridge semantics.
- `sdkwork-im-app-sdk` owns app-business HTTP routes such as portal access, notifications,
  automation, media provider health, and principal-profile provider health app APIs.
- Generated app transport must not import, vendor, or regenerate `sdkwork-iam-app-sdk`,
  `sdkwork-aiot-app-sdk`, `sdkwork-im-sdk`, or `sdkwork-rtc-sdk`; consumers compose those SDKs at
  the app SDK boundary.

Machine-readable contract fields:

| Field | `sdkwork-iam-app-sdk` | `sdkwork-im-sdk` | `sdkwork-aiot-app-sdk` | `sdkwork-rtc-sdk` |
| --- | --- | --- | --- | --- |
| `sdkDependencies[].workspace` | `sdkwork-iam-app-sdk` | `sdkwork-im-sdk` | `sdkwork-aiot-app-sdk` | `sdkwork-rtc-sdk` |
| `sdkDependencies[].role` | `appbase-identity-and-session-capability` | `standardized-im-capability` | `device-aiot-app-capability` | `provider-standard-rtc-runtime` |
| `sdkDependencies[].required` | `true` | `true` | `true` | `true` |
| `sdkDependencies[].dependencyMode` | `consumer-sdk` | `consumer-sdk` | `consumer-sdk` | `consumer-sdk` |
| `sdkDependencies[].apiPrefix` | `/app/v3/api` | `/im/v3/api` | `/app/v3/api/iot` | `null` |
| `sdkDependencies[].generatedTransportImportPolicy` | `forbidden` | `forbidden` | `forbidden` | `forbidden` |

Package-level dependency names:

| Language | Appbase app SDK dependency | IM SDK dependency | AIoT app SDK dependency | RTC SDK dependency |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/iam-app-sdk` | `@sdkwork/im-sdk` | `@sdkwork/aiot-app-sdk` | `@sdkwork/rtc-sdk` |
| Flutter | `sdkwork_iam_app_sdk` | `im_sdk` | `sdkwork_aiot_app_sdk` | `rtc_sdk` |
| Rust | `sdkwork-iam-app-sdk` | `im-sdk` | `sdkwork-aiot-app-sdk` | `rtc_sdk` |
| Java | `com.sdkwork:sdkwork-iam-app-sdk` | `com.sdkwork:im-sdk` | `com.sdkwork:sdkwork-aiot-app-sdk` | `com.sdkwork:rtc-sdk` |
| C# | `SDKWork.Appbase.AppSdk` | `Sdkwork.Im.Sdk` | `SDKWork.Aiot.AppSdk` | `Sdkwork.Rtc.Sdk` |
| Swift | `sdkwork-iam-app-sdk` | `ImSdk` | `sdkwork-aiot-app-sdk` | `RtcSdk` |
| Kotlin | `com.sdkwork:sdkwork-iam-app-sdk` | `com.sdkwork:im-sdk` | `com.sdkwork:sdkwork-aiot-app-sdk` | `com.sdkwork:rtc-sdk` |
| Go | `github.com/sdkwork/sdkwork-iam-app-sdk` | `github.com/sdkwork/im-sdk` | `github.com/sdkwork/sdkwork-aiot-app-sdk` | `github.com/sdkwork/rtc-sdk` |
| Python | `sdkwork-iam-app-sdk` | `sdkwork-im-sdk` | `sdkwork-aiot-app-sdk` | `sdkwork-rtc-sdk` |

## Contract Files

- `openapi/sdkwork-im-app-api.openapi.yaml`
  Authority OpenAPI 3.x contract for `/app/v3/api`.
- `openapi/sdkwork-im-app-api.sdkgen.yaml`
  Default generator-compatible derived input.
- `openapi/sdkwork-im-app-api.flutter.sdkgen.yaml`
  Flutter-compatible derived input with primitive component refs expanded.

## Generation

Primary Node entrypoint:

```powershell
node .\bin\generate-sdk.mjs --language typescript --language flutter
```

PowerShell:

```powershell
.\bin\generate-sdk.ps1 -Languages typescript,flutter
```

Bash:

```bash
./bin/generate-sdk.sh --language typescript --language flutter
```

Defaults:

- base URL: `http://127.0.0.1:18079`
- schema URL: `/app/v3/openapi.json`
- API prefix: `/app/v3/api`
- SDK name: `sdkwork-im-app-sdk`
- SDK target/type: `app`
- standard profile: `sdkwork-v3`

Generated output is written under language-specific `sdkwork-im-app-sdk-*` directories. Do not edit
generated output by hand; update the OpenAPI contract or generator inputs and regenerate.

## Flutter Layered Boundary

Flutter keeps both generated and manual-owned layers:

- generated transport package:
  `sdkwork-im-app-sdk-flutter/generated/server-openapi` (`im_app_api_generated`)
- consumer-facing composed package:
  `sdkwork-im-app-sdk-flutter/composed` (`im_app_sdk`)

The composed package re-exports generated transport and provides `ImAppSdkClient` plus semantic
modules (`portal`, `notification`, `automation`, `provider`, `rtc`). Keep HTTP
transport ownership in generated output and place manual ergonomics only in `composed`.

## Verification

```powershell
node .\bin\verify-sdk.mjs
```

The verifier checks the `/app/v3/api` OpenAPI surface, appbase route exclusion, dual-token
`AuthToken` and `AccessToken` security, problem-detail errors, generated language manifests,
TypeScript `SdkworkImAppClient` plus `SdkworkAppClient` compatibility alias surface parity, and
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

- `SdkworkImAppClient`
- `SdkworkAppClient`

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
<!-- sdkwork-docs:hash=a9c5d785d5f8ed9fa11f6d37084e673d90f110f9fa62294c88e1733a83c02faa template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork IM App API SDK |
| SDK family | `sdkwork-im-app-sdk` |
| SDK owner | `sdkwork-im` |
| API authority | `sdkwork-im.app` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | api-key-or-dual-token |
| Primary client | `SdkworkImAppClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `automation.agentResponses` | `create` | `POST /app/v3/api/automation/agent_responses` | api-key-or-dual-token | `automation.agentResponses.create` | Start an agent response stream |
| `automation.agentResponses` | `complete` | `POST /app/v3/api/automation/agent_responses/{streamId}/complete` | api-key-or-dual-token | `automation.agentResponses.complete` | Complete an agent response stream |
| `automation.agentResponses.frames` | `create` | `POST /app/v3/api/automation/agent_responses/{streamId}/frames` | api-key-or-dual-token | `automation.agentResponses.frames.create` | Append a frame to an agent response stream |
| `automation.agentToolCalls` | `create` | `POST /app/v3/api/automation/agent_tool_calls` | api-key-or-dual-token | `automation.agentToolCalls.create` | Request an agent tool call |
| `automation.executions` | `create` | `POST /app/v3/api/automation/executions` | api-key-or-dual-token | `automation.executions.create` | Request an automation execution |
| `automation.executions` | `retrieve` | `GET /app/v3/api/automation/executions/{executionId}` | api-key-or-dual-token | `automation.executions.retrieve` | Get an automation execution |
| `automation.agentToolCalls` | `complete` | `POST /app/v3/api/automation/executions/{executionId}/agent_tool_calls/{toolCallId}/complete` | api-key-or-dual-token | `automation.agentToolCalls.complete` | Complete an agent tool call |
| `notifications` | `list` | `GET /app/v3/api/notifications` | api-key-or-dual-token | `notifications.list` | List notifications for the current principal |
| `notifications.requests` | `create` | `POST /app/v3/api/notifications/requests` | api-key-or-dual-token | `notifications.requests.create` | Request a notification task |
| `notifications` | `retrieve` | `GET /app/v3/api/notifications/{notificationId}` | api-key-or-dual-token | `notifications.retrieve` | Get a notification task |
| `portal.access` | `retrieve` | `GET /app/v3/api/portal/access` | api-key-or-dual-token | `portal.access.retrieve` | Read the tenant portal access snapshot |
| `portal.automation` | `retrieve` | `GET /app/v3/api/portal/automation` | api-key-or-dual-token | `portal.automation.retrieve` | Read the tenant automation snapshot |
| `portal.conversationSnapshot` | `retrieve` | `GET /app/v3/api/portal/conversations` | api-key-or-dual-token | `portal.conversationSnapshot.retrieve` | Read the tenant conversations snapshot |
| `portal.dashboard` | `retrieve` | `GET /app/v3/api/portal/dashboard` | api-key-or-dual-token | `portal.dashboard.retrieve` | Read the tenant dashboard snapshot |
| `portal.governance` | `retrieve` | `GET /app/v3/api/portal/governance` | api-key-or-dual-token | `portal.governance.retrieve` | Read the tenant governance snapshot |
| `portal.home` | `retrieve` | `GET /app/v3/api/portal/home` | api-key-or-dual-token | `portal.home.retrieve` | Read the tenant portal home snapshot |
| `portal.media` | `retrieve` | `GET /app/v3/api/portal/media` | api-key-or-dual-token | `portal.media.retrieve` | Read the tenant media snapshot |
| `portal.realtime` | `retrieve` | `GET /app/v3/api/portal/realtime` | api-key-or-dual-token | `portal.realtime.retrieve` | Read the tenant realtime snapshot |
| `portal.workspace` | `retrieve` | `GET /app/v3/api/portal/workspace` | api-key-or-dual-token | `portal.workspace.retrieve` | Read the current tenant workspace snapshot |
| `provider.mediaHealth` | `retrieve` | `GET /app/v3/api/media/provider_health` | api-key-or-dual-token | `provider.mediaHealth.retrieve` | Retrieve media provider health |
| `chat.conversations.knowledgebase` | `retrieve` | `GET /app/v3/api/chat/conversations/{conversationId}/knowledgebase` | api-key-or-dual-token | `chat.conversations.knowledgebase.retrieve` | Retrieve the group knowledgebase link |
| `chat.conversations.knowledgebase` | `create` | `POST /app/v3/api/chat/conversations/{conversationId}/knowledgebase` | api-key-or-dual-token | `chat.conversations.knowledgebase.create` | Lazily create the group knowledgebase |
| `chat.conversations.knowledgebase` | `launch` | `POST /app/v3/api/chat/conversations/{conversationId}/knowledgebase/launch` | api-key-or-dual-token | `chat.conversations.knowledgebase.launch` | Issue a one-time group knowledgebase launch ticket |
| `chat.conversations` | `archive` | `POST /app/v3/api/chat/conversations/{conversationId}/archive` | api-key-or-dual-token | `chat.conversations.archive` | Archive a group conversation and schedule its knowledgebase archive |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/im-app-sdk` | `npm install @sdkwork/im-app-sdk` | `sdkwork-im-app-sdk-typescript` | materialized |
| Python | `sdkwork-im-app-sdk` | `pip install sdkwork-im-app-sdk` | `sdkwork-im-app-sdk-python` | materialized |
| Go | `github.com/sdkwork/sdkwork-im-app-sdk` | `go get github.com/sdkwork/sdkwork-im-app-sdk` | `sdkwork-im-app-sdk-go` | materialized |
| Java | `com.sdkwork:sdkwork-im-app-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-im-app-sdk:LATEST` | `sdkwork-im-app-sdk-java` | materialized |
| Kotlin | `com.sdkwork:sdkwork-im-app-sdk` | `implementation("com.sdkwork:sdkwork-im-app-sdk:LATEST")` | `sdkwork-im-app-sdk-kotlin` | materialized |
| Rust | `sdkwork-im-app-sdk` | `cargo add sdkwork-im-app-sdk` | `sdkwork-im-app-sdk-rust` | materialized |
| C# | `Sdkwork.Im.AppApi.Generated` | `dotnet add package Sdkwork.Im.AppApi.Generated` | `sdkwork-im-app-sdk-csharp` | materialized |
| Swift | `ImAppApiGenerated` | `# Add package dependency: ImAppApiGenerated` | `sdkwork-im-app-sdk-swift` | materialized |
| Flutter | `sdkwork_im_app_sdk` | `flutter pub add sdkwork_im_app_sdk` | `sdkwork-im-app-sdk-flutter` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-identity-and-session-capability | `-` | `/app/v3/api` | csharp: SDKWork.Appbase.AppSdk; flutter: sdkwork_iam_app_sdk; go: github.com/sdkwork/sdkwork-iam-app-sdk; java: com.sdkwork:sdkwork-iam-app-sdk; kotlin: com.... |
| `sdkwork-im-sdk` | standardized-im-capability | `-` | `/im/v3/api` | csharp: Sdkwork.Im.Sdk; flutter: im_sdk; go: github.com/sdkwork/im-sdk; java: com.sdkwork:im-sdk; kotlin: com.sdkwork:im-sdk; python: sdkwork-im-sdk; rust: i... |
| `sdkwork-aiot-app-sdk` | device-aiot-app-capability | `-` | `/app/v3/api/iot` | csharp: SDKWork.Aiot.AppSdk; flutter: sdkwork_aiot_app_sdk; go: github.com/sdkwork/sdkwork-aiot-app-sdk; java: com.sdkwork:sdkwork-aiot-app-sdk; kotlin: com.... |
| `sdkwork-rtc-sdk` | provider-standard-rtc-runtime | `-` | `null` | csharp: Sdkwork.Rtc.Sdk; flutter: rtc_sdk; go: github.com/sdkwork/rtc-sdk; java: com.sdkwork:rtc-sdk; kotlin: com.sdkwork:rtc-sdk; python: sdkwork-rtc-sdk; r... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [im-app-sdk-integration/SKILL.md](skills/im-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-im-app-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-python/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-go/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-java/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-kotlin/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-rust/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-csharp/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-swift/generated/server-openapi/README.md`, `sdkwork-im-app-sdk-flutter/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-im-app-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
