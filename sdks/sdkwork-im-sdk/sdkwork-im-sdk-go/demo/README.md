# Go Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `github.com/sdkwork/sdkwork-im-sdk`

`main.go` is the complete Go demo for the unified game data transfer
contract. It defines `GameDataProfile` (scenario/schema validation, reserved
`metadata` keys, and the cross-language game envelope), then runs the
`realtime-state`, `reliable-event`, `bulk-snapshot`, and
`broadcast-announcement` scenarios through the generated `client.Data` API
with publish, pull verification, ACK, and channel cleanup.

## Run

```bash
cd sdks/sdkwork-im-sdk/sdkwork-im-sdk-go/demo
# Provide the generated module and sdk-common-go through your Go workspace
# (e.g. go.work / replace directives pointing at ../generated/server-openapi).
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
go run .
```

Static check:

```bash
gofmt -l sdks/sdkwork-im-sdk/sdkwork-im-sdk-go/demo/main.go
```

The generated Go response wrappers carry `Data interface{}`; the demo decodes
`data.item` / `data.items` through `encoding/json`. Game payload profiles map
onto the same generic channel policy and `sdkwork.data.*` metadata keys used by
every other SDK language.
