# IM Application Demo Modules

Status: active
Owner: `im-platform`
Updated: 2027-01-02
Specs:
`../../../sdkwork-specs/APP_DEMO_SPEC.md`,
`../../../sdkwork-specs/APP_COMPOSITION_SPEC.md`,
`../../../sdkwork-specs/APP_PERFORMANCE_ARCHITECTURE_SPEC.md`

This guide explains the independent demo package shipped in each IM client application root.
Every demo package follows the cross-architecture
[`APP_DEMO_SPEC.md`](../../../sdkwork-specs/APP_DEMO_SPEC.md) contract: one manifest, one package,
one runnable demo per feature, lazy-loaded under an `app.demo.*` route namespace, disabled by
default in production, and consuming the application's injected SDK composition boundary.

## Demo Package Matrix

| Application root | Architecture | Demo package | Package path | Route namespace | Entry |
| --- | --- | --- | --- | --- | --- |
| `apps/sdkwork-im-pc` | `pc` | `@sdkwork/im-pc-demo` | `packages/sdkwork-im-pc-demo` | `app.demo.im-pc` | `/demo` |
| `apps/sdkwork-im-h5` | `h5` | `@sdkwork/im-h5-demo` | `packages/sdkwork-im-h5-demo` | `app.demo.im-h5` | `#/demo` |
| `apps/sdkwork-im-mini-program` | `mini-program` | `@sdkwork/im-mp-demo` | `packages/sdkwork-im-mp-demo` | `app.demo.im-mp` | package service/registry |
| `apps/sdkwork-im-flutter-mobile` | `flutter-mobile` | `sdkwork_im_flutter_mobile_demo` | `packages/sdkwork_im_flutter_mobile_demo` | `app.demo.im-flutter` | `ImFlutterDataTransferDemoPage` |
| `apps/sdkwork-im-harmony-mobile` | `harmony-mobile` | `@sdkwork/sdkwork-im-harmony-mobile-demo` | `packages/sdkwork-im-harmony-mobile-demo` | `app.demo.im-harmony` | `ImHarmonyDataTransferDemoPage` |

Each package contains `demo.manifest.json` with one feature entry per data-transfer capability:
direct channel, group channel, broadcast channel, publish bytes/JSON, pull + ACK recovery, live
subscribe/frames, chunked large publish, and caller-scoped stats/pagination.

## Enabling And Running

- **PC:** start the PC app with its normal dev command and open `/demo` after signing in.
  The route is lazy-loaded by `apps/sdkwork-im-pc/src/bootstrap/routes.tsx` and uses
  `getImSdkClient()` from `@sdkwork/im-pc-core`.
- **H5:** open `#/demo` in the H5 app after signing in. The route is lazy-loaded as a child of
  `ImH5Shell` in `apps/sdkwork-im-h5/src/App.tsx` and uses `getImSdkClient()` from
  `@sdkwork/im-h5-core/sdk/imSdkClient`.
- **Mini program:** import `createImMpDataTransferDemoService` and `imMpDemoFeatures` from
  `@sdkwork/im-mp-demo` in a development/demo build page; inject the resolver backed by
  `@sdkwork/im-mp-core/sdk`. The default release route composition is unchanged.
- **Flutter:** non-production builds (`AppEnvConfig.environment != 'production'`) show a
  `Demo` tab in `apps/sdkwork-im-flutter-mobile/lib/app_auth_gate.dart`. `lib/demo/demo_home.dart`
  binds `ImFlutterDataTransferDemoService` to the injected `getSdkClients().im` bundle, so all
  eight features run through the core SDK and the composed live data stream; `imFlutterDemoFeatures`
  provides the catalog metadata.
- **HarmonyOS:** use `ImHarmonyDataTransferDemoPage` and `IM_HARMONY_DEMO_FEATURES` from
  `sdkwork-im-harmony-mobile-demo` in a development/demo entry and inject `onRunFeature` backed by
  the app's core SDK ports.

Production builds must not mount demo routes or include `production` in a manifest's
`enabledByDefaultIn`; the validator enforces the manifest rule and the PC/H5 bootstraps gate the
lazy demo route on the Vite runtime mode so `*.production` builds never import the demo chunk.
The mini-program demo service resolves the shared `@sdkwork/im-mp-core` SDK client and waits for
the live stream open/subscribed/published events with bounded timeouts instead of assuming an
optimistic send.

## Scaffolding Another Application Or Feature

Any SDKWork application architecture or `app.appType` can be scaffolded with the shared standard
tool:

```bash
node ../sdkwork-specs/tools/scaffold-app-demo.mjs \
  --root . \
  --app-root apps/sdkwork-example-pc \
  --architecture pc \
  --app-type APP_REACT \
  --feature move-sync
```

The generated package follows the same manifest/entry/package-name contract validated by the
checker below.

## Verification

From the repository root:

```bash
node --test scripts/dev/sdkwork-im-app-demos.test.mjs
node --test apps/sdkwork-im-mini-program/tests/mini-program-demo-service.test.mjs
(cd apps/sdkwork-im-flutter-mobile/packages/sdkwork_im_flutter_mobile_demo && flutter test)
(cd sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/composed/im_sdk_composed && flutter test)
node ../sdkwork-specs/tools/check-app-demo-standard.mjs --root .
node ../sdkwork-specs/tools/check-app-demo-standard.mjs --root . --feature channel-direct
node scripts/dev/sdkwork-im-component-spec-consistency.test.mjs
```

`scripts/dev/sdkwork-im-app-demos.test.mjs` validates every active app root's demo manifest,
package path, entry file, unique feature/route ids, and PC/H5 lazy route wiring. The global
checker validates the same manifest contract for any SDKWork repository that adopts
`APP_DEMO_SPEC.md`.
