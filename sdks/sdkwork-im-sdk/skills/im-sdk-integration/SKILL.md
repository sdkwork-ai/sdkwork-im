---
name: im-sdk-integration
description: Use when integrating, calling, or reviewing the sdkwork-im-sdk SDK for the open-api surface so that an agent installs the right language package, wires authentication, and calls generated resource operations correctly.
license: AGPL-3.0-or-later
allowed-tools: Read, Grep, Glob, Bash
owner: sdkwork-im
module: sdkwork-im-sdk
standards: SDK_DOCUMENTATION_SPEC.md, SDK_SPEC.md, AGENT_SKILLS_SPEC.md
---

# sdkwork-im-sdk Integration

## When to use

Use this skill when a task installs, configures, calls, reviews, or troubleshoots the `sdkwork-im-sdk` SDK (`sdkwork-im.im`, `/im/v3/api`) from application, service, or tooling code.

Do not use this skill for dependency-owned capabilities, for regenerating OpenAPI contracts, or for replacing missing methods with raw HTTP.

## Inputs

- `sdks/sdkwork-im-sdk/sdk-capabilities.json` — machine-readable operations, languages, dependencies, constraints
- `sdks/sdkwork-im-sdk/AGENTS.md` — integration rules and call pattern
- `sdks/sdkwork-im-sdk/README.md` — contract table and generated operation index
- Target repository bootstrap and credential wiring code

## Workflow

1. Read `sdks/sdkwork-im-sdk/sdk-capabilities.json` to confirm the authority, surface, auth modes, and target language package.
2. Pick the consumer package for the target language from the list below. Never import the `-generated-` transport package from application code.
   - TypeScript: `@sdkwork/im-sdk` — `npm install @sdkwork/im-sdk` (materialized)
   - Python: `sdkwork-im-sdk` — `pip install sdkwork-im-sdk` (materialized)
   - Go: `github.com/sdkwork/sdkwork-im-sdk` — `go get github.com/sdkwork/sdkwork-im-sdk` (materialized)
   - Java: `com.sdkwork:sdkwork-im-sdk` — `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-im-sdk:LATEST` (materialized)
   - Kotlin: `com.sdkwork:sdkwork-im-sdk` — `implementation("com.sdkwork:sdkwork-im-sdk:LATEST")` (materialized)
   - Rust: `sdkwork-im-sdk` — `cargo add sdkwork-im-sdk` (materialized)
   - C#: `Sdkwork.Im.Sdk.Generated` — `dotnet add package Sdkwork.Im.Sdk.Generated` (materialized)
   - Swift: `ImSdkGenerated` — `# Add package dependency: ImSdkGenerated` (materialized)
3. Construct the client once during application bootstrap using the constructor in the generated package README, and bind the shared `TokenManager` or declared credential provider.
4. Call resource-style operation ids from the capability index (for example `client.<resource>.<action>(...)`); use `.raw` only when status, headers, or the full envelope are needed.
5. Map failures through `ProblemDetail` (`code`, `traceId`); never parse legacy string result codes or synthesize `traceId`/`X-Request-Id`.
6. If a capability is missing, extend the owning OpenAPI contract and regenerate; never patch `generated/`.

## Data Transfer Application Scenarios

Use generated data APIs (`client.data` / `client.Data` / `client.data_`) for
channel management, publish, pull, ACK, and stats. TypeScript/Flutter composed
clients also expose the live CCP data stream.

When a game adds its own data capability, declare a profile instead of adding
server branches or a second transport:

1. Pick a scenario from the unified catalog: `realtime-state` (realtime tier,
   `http` disallowed), `reliable-event` (standard tier), `bulk-snapshot` (bulk
   tier), or `broadcast-announcement` (broadcast mode, standard tier).
2. Validate `gameKey`/`schema` (`[a-z0-9][a-z0-9._-]*`), positive
   `schemaVersion`, and scenario/mode/tier/protocol consistency client-side.
3. Map the profile to the generic channel create request and write the reserved
   metadata keys `sdkwork.game.key`, `sdkwork.data.scenario`,
   `sdkwork.data.schema`, `sdkwork.data.schemaVersion`; keep game-specific
   policy in other metadata keys.
4. Wrap JSON game payloads in the shared envelope
   `{schema, schemaVersion, gameKey, sentAtMs, payload}`; keep int64 fields as
   decimal strings; put binary payloads on a profile-identified channel with an
   explicit `contentType`.
5. Use stable `clientMessageId` for retries, pull with saved sequence after
   reconnect, ACK the last applied sequence, and honor `Retry-After` /
   `retryAfterMs`.
6. Reuse the profile/envelope helpers in `@sdkwork/im-sdk` or
   `im_sdk_composed`; for other languages follow the complete demo under
   `sdkwork-im-sdk-<language>/demo/`.

Authoritative scenario guide:
`docs/guides/integrator/im-data-transfer-game-scenarios.md`. Contract:
`specs/IM_DATA_TRANSFER_SPEC.md` section 8.

## Rules

- Follow `SDK_DOCUMENTATION_SPEC.md`, `SDK_SPEC.md`, and `AGENT_SKILLS_SPEC.md`.
- Do not edit generated transport output under `generated/` by hand.
- Do not send tenant selectors, manual auth headers, `X-Request-Id`, or client-generated trace ids.
- Do not copy dependency-owned operations into this SDK; use packages from `sdkDependencies`.
- Do not expose backend SDK clients outside `backend-admin` package boundaries.
- Do not hard-code credentials, tokens, or environment-specific base URLs.

## Verification

Run from the repository root:

```bash
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

## Output

Report the chosen language package, the wired credential mechanism, the resource operations used, and the verification result for `sdkwork-im-sdk`. Leave generated code untouched and no new artifacts beyond the requested integration change.
