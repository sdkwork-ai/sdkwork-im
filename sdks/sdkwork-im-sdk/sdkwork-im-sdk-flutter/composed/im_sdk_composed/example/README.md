# Flutter Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `im_sdk_composed`

This example demonstrates the complete unified IM data transfer flow from a
Flutter/Dart client through the composed SDK facade:

- `createImDataGameProfile` / `createImGameDataChannelRequest` map a game profile
  to the generic channel policy and reserved metadata keys.
- `createImGameDataEnvelope` wraps game payloads in the shared cross-language
  envelope; `parseImGameDataEnvelope` validates incoming pulls and live frames.
- The demo runs `realtime-state` (direct), `reliable-event` (group),
  `bulk-snapshot` (group), and `broadcast-announcement` (broadcast) scenarios
  end to end with publish, pull verification, ACK, and channel cleanup.
- With `IM_ENABLE_LIVE=1` it also connects the composed WebSocket CCP data
  stream, subscribes, publishes a live envelope, and verifies a received frame.

## Run

```bash
cd sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/composed/im_sdk_composed
flutter pub get
flutter analyze example/data_transfer_game_demo.dart
```

The example is a `main()` entrypoint. Run it from a Flutter host/app target
(for example `flutter run -d <device> -t example/data_transfer_game_demo.dart`
inside an app that depends on this package) with:

```bash
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
<flutter run command>
```

Set `IM_ENABLE_LIVE=1` to include the WebSocket live stream scenario.
