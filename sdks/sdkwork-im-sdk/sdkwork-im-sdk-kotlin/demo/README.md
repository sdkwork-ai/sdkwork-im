# Kotlin Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `com.sdkwork:sdkwork-im-sdk`

`DataTransferGameDemo.kt` is the complete Kotlin demo for the unified game
data transfer contract. It defines `GameDataProfile` with scenario/schema
validation, reserved `metadata` keys, and the shared envelope builder; `main`
runs all four scenarios through the generated `data_` API with publish, pull
verification, ACK, and channel cleanup.

## Run

Add the demo source to a JVM application module that depends on the generated
Kotlin SDK (`../generated/server-openapi`, with `sdk-common`, `okhttp3`, and
Jackson dependencies) and has `kotlinx-coroutines-core`, then:

```bash
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
./gradlew run -PmainClass=com.sdkwork.im.sdk.demo.DataTransferGameDemoKt
```

The generated response wrapper exposes `data_: Any`; the demo normalizes it to
`Map<String, Any?>` and reads `item.channelId`, `item.message`, and `items[]`.
