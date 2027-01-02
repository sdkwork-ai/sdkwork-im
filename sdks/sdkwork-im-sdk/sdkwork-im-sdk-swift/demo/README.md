# Swift Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `ImSDK` (`ImSdkGenerated`)

`DataTransferGameDemo.swift` is the complete Swift demo for the unified game
data transfer contract. `GameDataProfile` validates and resolves the game
profile into the generic `CreateDataChannelRequest` and reserved metadata keys,
and the async demo runs the four scenarios (direct realtime state, group
reliable events, group bulk snapshot, broadcast announcement) with envelope
publish, pull verification, ACK, and channel cleanup.

## Run

Create an executable target (or an Xcode command-line target) that depends on
the generated Swift package (`ImSdkGenerated` product `ImSDK`) and
`SDKworkCommon`, add `DataTransferGameDemo.swift`, then run:

```bash
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
swift run
```

The generated response wrapper exposes `data: Any?` decoded from JSON; the
demo normalizes it to `[String: Any]` and reads `item.channelId`,
`item.message`, and `items[]`.
