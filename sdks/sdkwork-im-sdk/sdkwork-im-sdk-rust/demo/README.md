# Rust Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `sdkwork-im-sdk`

This standalone Cargo demo depends on the generated Rust transport crate by
path (`../generated/server-openapi`) and runs the complete unified game data
transfer flow:

- `GameDataProfile` validates and resolves the four game scenarios into the
  generic channel create request with reserved profile metadata keys.
- The demo publishes the cross-language game envelope over HTTP, pulls and
  validates retained envelopes, ACKs delivery, and deletes each channel.
- It covers `realtime-state` (direct), `reliable-event` (group),
  `bulk-snapshot` (group), and `broadcast-announcement` (broadcast).

## Build And Run

```bash
cd sdks/sdkwork-im-sdk/sdkwork-im-sdk-rust/demo
cargo check
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
cargo run
```

The generated client methods return unwrapped payload DTOs
(`DataChannelView`, `DataPublishResultView`, `DataMessageListData`), so the
demo reads `channel.channel_id`, `published.message.seq`, and `page.items`.
