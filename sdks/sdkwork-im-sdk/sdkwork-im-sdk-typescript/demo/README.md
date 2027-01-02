# TypeScript Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `@sdkwork/im-sdk`

This runnable demo shows how a game integrates the unified IM data transfer
contract through the composed TypeScript SDK. It exercises all four
game-defined transfer scenarios on a real gateway, verifies the uniform game
data envelope on pull, ACKs the delivered sequence, and optionally drives the
live WebSocket CCP data stream.

## Application Scenarios

| Scenario | Channel | Tier | What the demo proves |
| --- | --- | --- | --- |
| `realtime-state` | `direct` | `realtime` | 1:1 position/state frames over UDP-capable policy |
| `reliable-event` | `group` | `standard` | Match events with idempotent publish, pull, and ACK recovery |
| `bulk-snapshot` | `group` | `bulk` | Large replay/world snapshot over the bulk lane |
| `broadcast-announcement` | `broadcast` | `standard` | Owner-published arena announcements to subscribers |
| Live stream (optional) | `group` | `standard` | WebSocket CCP subscribe/publish/frame + envelope parse |

The game only declares its profile (`gameKey`, `scenario`, `schema`,
`schemaVersion`, limits, and private metadata). Transport policy, scope
isolation, rate limits, retention, and delivery semantics stay in the generic
server runtime.

## Run

```bash
pnpm install
pnpm --filter @sdkwork/im-sdk build

IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
pnpm exec tsx sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/demo/data_transfer_game_demo.ts
```

Set `IM_ENABLE_LIVE=1` to also run the WebSocket live stream scenario.
`IM_DEMO_PEER_ID` defaults to `2` and is added as a member/subscriber for the
group and broadcast scenarios; the direct scenario uses it as the channel peer.
The script uses unique channel names and deletes every channel it creates.

Verify the demo compiles against the built package:

```bash
pnpm exec tsc --noEmit --target ES2022 --module NodeNext \
  --moduleResolution NodeNext --strict --skipLibCheck \
  sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/demo/data_transfer_game_demo.ts
```
