# Repository Guidelines

## SDKWORK Soul

Read `../sdkwork-specs/SOUL.md` before executing tasks in this module. Follow specs before memory, dictionary before context, stop on ambiguity, and evidence before completion.

## SDKWORK Standards

Resolve the global authority once: `../sdkwork-specs/README.md`, `../sdkwork-specs/SOUL.md`, and `../sdkwork-specs/AGENTS_SPEC.md`. Read only the README task-matrix row and task-specific spec sections.

## Application Identity

This module owns the PostgreSQL schema authority: baseline DDL, ordered forward migrations, seeds, and materialized database contracts. One deployed workspace has one authoritative database and one active schema matching the database name.

## Local Dictionary Structure

- `AGENTS.md`: module agent entrypoint.
- `ddl/baseline/`: fresh-install baseline DDL per database.
- `migrations/`: ordered forward migrations; never edited after release.
- `ddl/`, `contract/`, and `drift/`: materialized schema/contract artifacts and drift checks.
- `seeds/`: seed manifests and data; `fixtures/` holds test fixtures.
- `../crates/`/`../services/`/`../adapters/`: SQL consumers.

## Spec Resolution Order

1. Read this `AGENTS.md` and `README.md`.
2. Read root `AGENTS.md` tenant/organization and single-schema rules.
3. Read `../sdkwork-specs/README.md` task matrix and selected database specs.
4. Inspect baseline, migrations, and repository SQL before writing DDL.

## Required Specs By Task Type

- Any schema/migration change: `DATABASE_SPEC.md`, `MIGRATION_SPEC.md`, `PRIVACY_SPEC.md`, `TEST_SPEC.md`.
- Tenant/organization subject columns: root `AGENTS.md` tenant identity standard, `API_SPEC.md` §10.4, `DATABASE_SPEC.md` §16.
- Query/list/index work: `DATABASE_SPEC.md` §10/§13/§20, `LIST_QUERY_SPEC.md`, `PAGINATION_SPEC.md`, `PERFORMANCE_SPEC.md`.
- Seed/bootstrap data: `DATABASE_FRAMEWORK_SPEC.md`, `DATABASE_SPEC.md`, `MIGRATION_SPEC.md`.

## Code Style Rules

Read `../sdkwork-specs/CODE_STYLE_SPEC.md` and `../sdkwork-specs/NAMING_SPEC.md` before changes. No ad hoc repair DDL or request-time schema probing; add a reviewed forward migration plus baseline end-state and materialized contract. Scope predicates bind verified tenant and organization ids; no nullable/widening organization scope. High-volume payloads stay out of hot list projections.

## Build, Test, and Verification

- Apply migrations to a disposable PostgreSQL schema and run the owning service integration tests.
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root ..`
- `node ../sdkwork-specs/tools/check-database-framework-standard.mjs --root ..` when database-framework contracts change.
- Record exact commands and important outputs; never rewrite released migrations or delete files by wildcard.

## Agent Execution Rules

Use progressive loading; read only touched migrations/schema contracts. Keep baseline and migration chain converging to the same end state. Do not hand-edit generated SDKs from schema changes; update `apis/` and regenerate when contracts change.

## App SDK Consumer Imports

Database schema changes that affect API resources require updating the owning API authority and regenerating SDKs; consumers use generated SDKs rather than database access.

## HTTP API Response Envelope

Contract changes affected by schema updates follow root `AGENTS.md` "HTTP Contract Envelope Authority" and the API validators.

## Human Review Rules

Request human review before changing database migrations, baseline schema, tenant scope columns, production deployment config, or deleting tracked files.

<!-- SDKWORK-APP-PERFORMANCE-STANDARD: v1 -->
## Application Architecture, Page-Load Performance, And Delivery Security

Every client/web application in this module is bound by the SDKWork page-load performance architecture and delivery security standard before any route, page, bundle, asset, SSR/edge, or client-renderer change. High-performance structure is the default at creation time: scaffold the route/service/SDK lazy boundaries, performance contract, and gates before implementing features.

- Authorities: `../../sdkwork-specs/APP_PERFORMANCE_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/PERFORMANCE_SPEC.md` §4, `../../sdkwork-specs/SECURITY_SPEC.md` §4, `../../sdkwork-specs/FRONTEND_CODE_SPEC.md` §6, and the matching root architecture spec (`../../sdkwork-specs/APP_PC_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/APP_H5_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/APP_PAD_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/APP_STATIC_WEB_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/FLUTTER_APP_MOBILE_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/MINI_PROGRAM_APP_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/UNIAPP_APP_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/UNIAPP_X_APP_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/ANDROID_APP_MOBILE_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/IOS_APP_MOBILE_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/HARMONY_APP_MOBILE_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/DESKTOP_APP_ARCHITECTURE_SPEC.md`, `../../sdkwork-specs/UNITY_APP_ARCHITECTURE_SPEC.md`).
- **First screen must not download the application**: the initial graph is measured from the built HTML entry (entry script + module preloads + CSS + static import closure). Page-class budgets: `web-desktop` <= 400 KiB JS / 48 KiB CSS / 448 KiB total / 160 KiB largest chunk / 96 assets; `web-mobile` <= 260/40/300/150/64; `transactional` <= 120/10/130/32/32; `static-web` content readable without JS, JS <= 50 KiB, CSS <= 60 KiB, total <= 110 KiB. A home/landing/sign-in/payment first route MUST NOT fetch unrelated feature bundles, admin/console bundles, editors, charts, PDF/office engines, 3D/maps/media players, WASM runtimes, or generated SDKs of other routes.
- **Mandatory code splitting**: every PC/pad/H5/web route is a dynamic `import()`/lazy route boundary; entry and shell modules load only bootstrap, providers, shell layout, router, session/auth, i18n, and theme. Sign-in/registration/OAuth/QR pages are their own lazy boundary only for unauthenticated auth routes, separate from the authenticated shell and auth status/fallback component. Heavy libraries (charts, rich editors/Markdown/syntax highlighters, PDF/office, 3D, maps, media players, QR/barcode, WASM, admin SDKs, feature barrels) MUST load on demand at the point of use. Use narrow subpath/named imports; never `import * as` over large UI/icon barrel packages.
- **Route/service/SDK lazy boundary**: a data-backed route loads its page module, feature service module, and owning generated SDK clients together through a route-scoped lazy service registry/boundary with localized loading and accessible error-with-retry state. Generated SDK clients use memoized lazy getters scoped per session/auth composition (return `null` without importing when the app/backend base URL is unconfigured; release rejected promises for retry). Shells MUST NOT statically import all feature services, construct every admin service at boot, or issue a boot-time `Promise.all` over all generated SDK imports. Optional cross-domain aggregate ports (dashboards/overviews) load only when invoked and contain a lazy chunk failure as that section's limitation. Route/subroute or authorization-scope change resets the lazy boundary/registry so a previous route's service value is never reused.
- **Bundler and asset delivery**: explicit shared vendor chunks (react/router/i18n); lazy route chunks MUST NOT be swept into the entry vendor chunk; no broad `manualChunks` grouping of whole sibling repositories or all auth/admin/app feature directories into one catch-all chunk; preload helper isolated; build fails on static chunk cycles. Production output uses content-hashed assets, `.gz`/`.br` sidecars for payloads >= 1 KiB or declared equivalent edge compression, immutable `/assets/*` cache, revalidated HTML and `no-store`/no-cache runtime env, and no public source maps.
- **HTML boot, SSR, and rendering**: module entry with `crossorigin` + `fetchpriority="high"`, deferred non-critical bootstrap scripts, preload of `/runtime-env.json`, and a minimal loading fallback. SSR/SSG is bounded by timeout/concurrency with a static/CSR fallback; hydration is route/island-bounded. Cache P0 session/current-user/runtime/branding with invalidation on logout/tenant or organization switch/permission change. First-screen fetches are bounded, deduplicated/single-flight, cancellable (`AbortController`), with bounded jittered retries and `429`/`Retry-After` respect. Lists MUST follow `../../sdkwork-specs/LIST_QUERY_SPEC.md`: no per-row query/SDK request fan-out or N+1, constant query/request count per page with batch hydration and owner-module list contracts; server pagination plus virtualisation beyond ~100 rows; no client-side slicing over fully downloaded arrays.
- **Images, media, fonts**: declare intrinsic dimensions/aspect ratio to prevent CLS; lazy-load below the fold; at most one `fetchpriority="high"` LCP image and never lazy-load the LCP image; use responsive modern formats and rendered-size thumbnails; system fonts or self-hosted WOFF2 subsets with `font-display: swap`; no oversized base64 payloads in HTML/entry chunks; icons tree-shaken per icon.
- **High concurrency and scale**: public pages and immutable artifacts are static-first, edge/CDN-cached so browser traffic does not scale origin application replicas. SSR/edge compute is bounded; request-storm amplification is prevented by single-flight refresh/session load, deduplicated mount fetches, bounded backoff/jitter, no unbounded polling. Claiming high-concurrency readiness requires load-test evidence (steady state, >= 3x peak headroom, p95 budgets) and cache-cold client load evidence on the declared device/network baseline.
- **Delivery security**: production edge emits CSP (`default-src 'self'`; `script-src 'self'` without `unsafe-inline`/`eval`; `object-src 'none'`; `base-uri 'self'`; bounded `connect-src`), HSTS, `X-Content-Type-Options: nosniff`, referrer/permissions policy. Only declared HTTPS third-party resources load (non-blocking, SRI + `crossorigin` where supported). Never ship secrets, session/auth/refresh tokens, private endpoints, or public source maps in artifacts; no `eval`/`new Function` in business code. Performance budgets never waive security controls.
- **Cross-architecture defaults** (`../../sdkwork-specs/APP_PERFORMANCE_ARCHITECTURE_SPEC.md` §9): PC/pad/H5 use route lazy + route service/SDK lazy boundaries + named vendor chunks + static cycle guard (H5 also dynamic feature runtime loaders and dedicated framework-free `transactional` entries). Static web puts primary content in HTML with progressive JS only. Flutter uses deferred components/lazy routes, AOT, `--tree-shake-icons`, split debug info, lazy lists and sized images, and no blocking UI-isolate work. Mini programs/uni-app/uni-app x use platform subpackages (root package target <= 1.5 MiB under 2 MiB platform limit, non-startup capabilities in subpackages), lazy component loading, bounded setData, no full-subpackage preload, and per-target contracts. Native Android/iOS/Harmony enable release shrinking, lazy feature modules, virtualised lists, downsampled images, off-main-thread work, and startup/jank evidence. Desktop renderers follow browser budgets with host/local work off the main thread (cold start <= 3 s). Unity uses a minimal boot scene, Addressables/on-demand asset bundles per feature/scene, stripping, and startup/scene-load evidence. Browser and non-browser roots record first-screen/startup evidence in `specs/performance.spec.json`.
- **Project contract and gates**: every client application root (browser and non-browser) records `specs/performance.spec.json` (schema `../../sdkwork-specs/schemas/sdkwork.performance.spec.schema.v1.json`) with architecture-matching entry `kind`, `pageClass`, budgets (non-browser: `firstInteractiveMsP75`/`routeTransitionMs`/`jankFrameRatioPercent`/`coldStartMsP75`/`rootPackageBytesMax`/`startupAssetBytesMax` as applicable), non-empty `lazyBoundaries`, `gateCommand`, and `evidence`, and wires the bundle/startup budget gate into build/verification/release. Scaffold these defaults before feature work. Before completion run:
  - `node ../../sdkwork-specs/tools/check-app-performance-standard.mjs --root .`
  - `node ../../sdkwork-specs/tools/audit-web-app-bundle-budget.mjs --dist <dist-dir> --html <entry.html> --class <page-class>` (add `--no-sidecars` only when the edge compresses dynamically).
- **AGENTS alignment gate**: this block is tool-owned; refresh with `node ../../sdkwork-specs/tools/sync-agent-app-performance-standard.mjs --workspace <workspace-root> --recursive --apply` (or `--root <repo-root> --recursive --apply` for one repository) and verify with `--recursive --check`. Repository/app verification/release automation MUST include the `--check` gate so implementation automatically aligns with the current standard.
- Exceptions follow `../../sdkwork-specs/GOVERNANCE_SPEC.md`; an exception never waives route/service/SDK splitting, forbidden-eager-import rules, delivery security headers, or first-screen limits without a dated removal milestone.
<!-- /SDKWORK-APP-PERFORMANCE-STANDARD: v1 -->

<!-- SDKWORK-OPEN-LIBS-STANDARD: v1 -->
## Open Platform Integration

Third-party open platform work: OAuth/OIDC and social login, mini programs, official accounts/open-platform authorization, payments, cloud, messaging, storage, open APIs, webhooks, and media — MUST follow `../../sdkwork-specs/OPEN_LIBS_SPEC.md`.

- Provider protocol definitions, endpoints/metadata, signing, cryptography, token exchange, userinfo parsing, and webhook verification live in `sdkwork-open-libs`; this repository MUST NOT reimplement them or call provider endpoints directly.
- Load `OPEN_LIBS_SPEC.md` only when the task reaches a third-party integration boundary, then load only the consumed capability crate/facade rules. Do not add provider endpoints to this block or AGENTS.md.
- Before completing such work, run `node ../../sdkwork-specs/tools/check-open-libs-standard.mjs --root .`. A migration gap requires an entry in `specs/open-libs-exceptions.json` with owner and expiry.

Authority: `../../sdkwork-specs/OPEN_LIBS_SPEC.md`.
<!-- /SDKWORK-OPEN-LIBS-STANDARD: v1 -->
