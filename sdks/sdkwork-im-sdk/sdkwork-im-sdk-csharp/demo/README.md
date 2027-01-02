# C# Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `Sdkwork.Im.Sdk.Generated`

`DataTransferGameDemo.cs` is a complete C# demo for the unified game data
transfer contract. `GameDataProfile` resolves the four game scenarios to the
generic channel policy and reserved `metadata` keys, and `RunScenarioAsync`
creates channels, adds members/subscribers, publishes the cross-language game
envelope, pulls and validates retained envelopes, ACKs delivery, and cleans up.

## Run

Add the demo file to a console project referencing the generated C# SDK
(`Sdkwork.Im.Sdk.Generated.csproj` and its `SDKwork.Common` dependency), then:

```bash
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
dotnet run
```

The generated response `Data` property is a `JsonElement`; the demo reads
`item.channelId`, `item.message.*`, and `items[]` through `JsonElement`.
