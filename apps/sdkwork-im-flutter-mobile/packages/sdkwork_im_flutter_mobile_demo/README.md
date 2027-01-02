# sdkwork_im_flutter_mobile_demo

Independent Flutter mobile data-transfer demo package for `sdkwork-im-flutter-mobile`.

- Manifest: `demo.manifest.json`
- Route namespace: `app.demo.im-flutter`
- Entry: `lib/sdkwork_im_flutter_mobile_demo.dart`
- SDK boundary: demo services accept injected clients/ports from `sdkwork_im_flutter_mobile_core`; no raw HTTP or manual auth headers.

## Features

`imFlutterDemoFeatures` defines one descriptor per data-transfer feature. `ImFlutterDataTransferDemoPage` renders
the demo catalog and lets QA run each feature through an injected runner callback.

## Verification

```bash
flutter test
node ../../../../scripts/dev/sdkwork-im-app-demos.test.mjs
```
