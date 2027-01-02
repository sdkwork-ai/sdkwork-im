# sdkwork-im-harmony-mobile-demo

Independent HarmonyOS ArkTS data-transfer demo package for `sdkwork-im-harmony-mobile`.

- Manifest: `demo.manifest.json`
- Route namespace: `app.demo.im-harmony`
- Entry: `src/main/ets/Index.ets`
- SDK boundary: consumes injected SDK services/ports from `sdkwork-im-harmony-mobile-core`; no raw HTTP or manual auth headers.

## Features

`IM_HARMONY_DEMO_FEATURES` lists one feature descriptor per data-transfer capability. `ImHarmonyDataTransferDemoPage`
renders the catalog and invokes the injected `onRunFeature` callback for the selected demo.

## Verification

```bash
node ../../../../scripts/dev/sdkwork-im-app-demos.test.mjs
```
