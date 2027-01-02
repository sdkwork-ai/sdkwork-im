# sdkwork_im_flutter_mobile_demo

Independent Flutter mobile data-transfer demo package for `sdkwork-im-flutter-mobile`.

- Manifest: `demo.manifest.json`
- Route namespace: `app.demo.im-flutter`
- Entry: `lib/sdkwork_im_flutter_mobile_demo.dart`
- SDK boundary: demo services accept injected clients/ports from `sdkwork_im_flutter_mobile_core`; no raw HTTP or manual auth headers.

## Features

`imFlutterDemoFeatures` defines one descriptor per data-transfer feature.
`ImFlutterDataTransferDemoService` runs all eight features through the injected
`ImSdkClientBundle`: HTTP channel/member/message calls go through the generated SDK and live
subscribe/frame/chunked-publish calls go through the composed `ImLiveConnection.data` stream.
`ImFlutterDataTransferDemoPage` renders the catalog and invokes the injected runner callback.

The Flutter application root mounts the demo as a separate `Demo` tab only when
`AppEnvConfig.environment != 'production'`, so production builds do not expose demo routes.

## Verification

```bash
flutter test
node ../../../../scripts/dev/sdkwork-im-app-demos.test.mjs
```
