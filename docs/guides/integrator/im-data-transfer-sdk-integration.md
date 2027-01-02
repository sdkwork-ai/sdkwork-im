# IM Data Transfer SDK Integration Guide

Status: active
Owner: `im-platform`
Updated: 2027-01-02
Specs:
`../../../sdkwork-specs/SDK_SPEC.md`,
`../../../sdkwork-specs/SDK_DOCUMENTATION_SPEC.md`,
`../../../sdkwork-specs/DOCUMENTATION_SPEC.md`

This guide is the third-party integration entrypoint for the Sdkwork IM tiered data
transfer capability. It explains how to pick an SDK, authenticate, manage channels,
publish and recover data, and wire the live network path for games and realtime
applications. Game application scenarios, custom game transfer profiles, and the
uniform game data envelope are documented in the
[game scenarios guide](im-data-transfer-game-scenarios.md).

Capability behavior and wire semantics remain authoritative in
[`specs/IM_DATA_TRANSFER_SPEC.md`](../../../specs/IM_DATA_TRANSFER_SPEC.md) and the
authored OpenAPI contract
[`apis/open-api/im/sdkwork-im-im.openapi.yaml`](../../../apis/open-api/im/sdkwork-im-im.openapi.yaml).
This guide links to those authorities instead of redefining them.

## 1. Capability Map

| Capability | Tiers | Channel modes | Transport path |
| --- | --- | --- | --- |
| Low-latency state sync | `realtime` | `direct`, `group`, `broadcast` | UDP, TCP, QUIC, WebSocket |
| Reliable application events | `standard` | `direct`, `group`, `broadcast` | TCP, QUIC, WebSocket, HTTP |
| Large payload / store-and-forward | `bulk` | `direct`, `group`, `broadcast` | TCP, QUIC, WebSocket, HTTP |
| Channel management | all | all | HTTP `/im/v3/api/data/*` |
| Game-defined transfer profiles | scenario-selected | direct/group/broadcast | Reserved channel `metadata` + SDK profile helpers |
| Uniform game data envelope | all | all | Shared JSON envelope on any HTTP/CCP data path |
| Catch-up recovery | `standard`, `bulk` | all | HTTP pull/ACK or CCP pull/ACK |
| Runtime observability | all | all | HTTP `/im/v3/api/data/stats` (caller-scoped) |

Integration rules that apply to every language:

- Use generated SDK clients or the composed `@sdkwork/im-sdk` package; do not hand-roll
  raw HTTP for these operations.
- `Authorization: Bearer <authToken>` plus `Access-Token: <accessToken>` is the IAM
  dual-token model; `API key` mode is mutually exclusive with token mode.
- Tenant and organization scope are resolved server-side from verified credentials.
  Never send tenant or organization selectors from application code.
- All 64-bit fields (`seq`, `ackedSeq`, `ttlMs`, `maxPayloadBytes`, timestamps,
  checksums, byte counters, and stats counters) are decimal strings on the wire.
  Keep them as strings in TypeScript/JavaScript; do not round-trip through `Number`.
- Payloads are base64 strings on HTTP and CCP JSON. Use the SDK encoding helpers where
  provided instead of manually building headers or envelopes.

## 2. SDK Matrix

| Language | Consumer package | Generated import / module | Client entry | Data API | Live data stream |
| --- | --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/im-sdk` | `@sdkwork/im-sdk` | `ImSdkClient` | `client.data` | `client.connect().data` (WebSocket/TCP/UDP) |
| Rust | `sdkwork-im-sdk` | `im_sdk_generated` | `SdkworkImClient` | `client.data()` | CCP contract (host transport) |
| Java | `com.sdkwork:sdkwork-im-sdk` | `com.sdkwork.im.sdk.generated` | `SdkworkImClient` | `client.getData()` | CCP contract (host transport) |
| Kotlin | `com.sdkwork:sdkwork-im-sdk` | `com.sdkwork.im.sdk.generated` | `SdkworkImClient` | `client.data_` | CCP contract (host transport) |
| C# | `Sdkwork.Im.Sdk.Generated` | `Sdkwork.Im.Sdk.Generated` | `SdkworkImClient` | `client.Data` | CCP contract (host transport) |
| Swift | `ImSdkGenerated` | `ImSDK` | `SdkworkImClient` | `client.data` | CCP contract (host transport) |
| Flutter / Dart | `sdkwork_im_sdk` | `im_sdk_generated` | `SdkworkImClient` | `client.data` | `ImSdkComposedClient.connect().data` (WebSocket/TCP/UDP) |
| Go | `github.com/sdkwork/sdkwork-im-sdk` | `github.com/sdkwork/im-sdk-generated` | `SdkworkImClient` | `client.Data` | CCP contract (host transport) |
| Python | `sdkwork-im-sdk` | `sdkwork_im_sdk_generated` | `SdkworkImClient` | `client.data.channels` | CCP contract (host transport) |

Consumer packages are the family-level integration targets documented by each
language workspace README; the generated import column matches the generated
workspace code used in the quickstarts below.

All nine language transports expose the 12 HTTP data operations through their
generated data API family. The TypeScript and Flutter composed packages additionally
ship the live CCP data stream client with handshake/reconnect support, fragment
reassembly, checksum validation, UDP session token propagation, and chunked large
publish support. Other languages can use the generated HTTP data API for management,
publish, pull/ACK, and stats, and follow the CCP frame contract in
[`specs/IM_DATA_TRANSFER_SPEC.md`](../../../specs/IM_DATA_TRANSFER_SPEC.md) when their
host application needs a long-lived live transport.

Every language workspace also includes a complete game data-transfer demo under
`sdkwork-im-sdk-<language>/demo/` (Flutter: `composed/im_sdk_composed/example/`).
Each demo defines the same game profile helper and uniform envelope over the
language's generated or composed SDK; see section 10 and the
[game scenarios guide](im-data-transfer-game-scenarios.md).

Generated response wrappers follow each generator's language convention:

- TypeScript and Rust generated data methods return the unwrapped payload DTO
  (`DataChannelView`, `DataPublishResultView`, `DataMessageListData`, ...) without the
  outer `code`/`data`/`traceId` envelope fields.
- Java, Kotlin, C#, Swift, Flutter, Go, and Python generated methods return the
  standard SDKWork response wrapper (`code`, `data`, `traceId`); extract the payload
  from `data` (for create-channel responses the new identifier is
  `data.item.channelId`).

Family-level machine entrypoints:

- [`sdks/sdkwork-im-sdk/README.md`](../../../sdks/sdkwork-im-sdk/README.md)
- [`sdks/sdkwork-im-sdk/AGENTS.md`](../../../sdks/sdkwork-im-sdk/AGENTS.md)
- [`sdks/sdkwork-im-sdk/sdk-capabilities.json`](../../../sdks/sdkwork-im-sdk/sdk-capabilities.json)
- [`sdks/sdkwork-im-sdk/skills/im-sdk-integration/SKILL.md`](../../../sdks/sdkwork-im-sdk/skills/im-sdk-integration/SKILL.md)
- Per-language workspaces: `sdks/sdkwork-im-sdk/sdkwork-im-sdk-<language>/README.md`

## 3. TypeScript End-to-End Quickstart

Install the consumer package:

```bash
npm install @sdkwork/im-sdk
```

The composed SDK exposes HTTP channel operations through `client.data` and live
realtime commands through `client.connect().data`.

```ts
import { ImSdkClient, decodeDataPayload } from '@sdkwork/im-sdk';

const client = new ImSdkClient({
  apiBaseUrl: process.env.IM_BASE_URL!,
  authToken: process.env.IM_AUTH_TOKEN!,
  accessToken: process.env.IM_ACCESS_TOKEN!,
});

// 1. Create a group channel for a match room.
const channel = await client.data.createGroupChannel('match-room-1', {
  deliveryClass: 'standard',
  allowedProtocols: ['tcp', 'websocket', 'udp'],
  ttlMs: '60000',
});

// Direct 1:1 channels are idempotent per canonical pair.
const direct = await client.data.createDirectChannel('player-2', {
  deliveryClass: 'realtime',
  allowedProtocols: ['udp', 'tcp'],
});

// Broadcast channels allow subscribers to self-join.
const arena = await client.data.createBroadcastChannel('arena-live', {
  deliveryClass: 'realtime',
});
await client.data.joinBroadcastChannel(arena.channelId, 'player-2');

// 2. Manage members and roles.
await client.data.addMember(channel.channelId, {
  principalId: 'player-2',
  role: 'member',
});
const members = await client.data.listMembers(channel.channelId, {
  pageSize: 50,
});

// 3. Publish binary or JSON payloads over HTTP (works for all runtimes).
await client.data.publishBytes(
  channel.channelId,
  new Uint8Array([1, 2, 3]),
  {
    clientMessageId: 'move-1',
    deliveryClass: 'standard',
    protocol: 'tcp',
  },
);
await client.data.publishJson(
  direct.channelId,
  { x: 10, y: 20, tick: 42 },
  {
    clientMessageId: 'position-1',
    deliveryClass: 'realtime',
    protocol: 'udp',
  },
);

// 4. Catch-up recovery through cursor pull + ACK.
const page = await client.data.listMessages(channel.channelId, {
  pageSize: 20,
});
for (const message of page.items) {
  const bytes = decodeDataPayload(message.payload);
  console.log('message', message.seq, bytes.byteLength);
}
await client.data.ack(channel.channelId, page.items.at(-1)?.seq ?? '0');

// 5. Live stream: subscribe, receive pushes, publish low-latency updates.
const live = await client.connect({
  transport: 'websocket', // Node/Desktop can use 'tcp' / 'udp'
  deviceId: 'game-client-1',
});
const offFrame = live.data.onFrame(({ message }) => {
  const bytes = decodeDataPayload(message.payload);
  console.log('live', message.channelId, message.seq, bytes.byteLength);
});
const offError = live.data.onError((error) => {
  console.warn('data error', error.code, error.message, error.retryAfterMs);
});
live.data.subscribe([channel.channelId, direct.channelId]);
live.data.publishJson(
  direct.channelId,
  { x: 11, y: 21, tick: 43 },
  { deliveryClass: 'realtime', protocol: 'udp', ttlMs: 5000 },
);
live.data.pull(channel.channelId, '0', 100);
live.data.ack(channel.channelId, '1');

// Clean up callbacks when the screen or match session ends.
offFrame();
offError();
live.disconnect();
```

Notes for TypeScript:

- `live.data.publish()` and `live.data.publishJson()` automatically split payloads
  above 32 KiB into `data.publish.chunk` frames (up to 8 MiB raw). Larger payloads
  should use `client.data.publishBytes` over HTTP.
- Server pushes above 128 KiB arrive as `data.fragment` frames and are reassembled by
  the SDK before `onFrame` fires.
- Use `decodeDataPayload` to convert base64 message payloads back to `Uint8Array`.
- Live `data.pull` is bounded by a ~192 KiB stream window budget (48 KiB on UDP).
  If a page contains a single message too large for a stream frame, the live command
  returns `data_payload_too_large`; fall back to
  `client.data.listMessages(channelId, ...)` over HTTP for that page, and keep the
  connection open.
- Chunked live publish completion (`data.published`) sets `payloadOmitted: true`
  and leaves `message.payload` empty while preserving `payloadBytes`, `checksum`,
  `seq`, and message metadata. Use the payload you published locally, or pull the
  stored message when you need its bytes again. `onPublished` exposes
  `payloadOmitted` on the event.
- `ImSdkClient` also works without live transport; `client.data` is sufficient for
  server-side or background integration.
- For browser WebSocket auth, default IAM mode sends credentials in the first
  `auth.init` frame; injected Node/Desktop websocket factories may forward headers.

## 4. Generated SDK Quickstarts

The snippets below use the exact generated method names and request models. For all
languages, `IM_BASE_URL`, `IM_AUTH_TOKEN`, and `IM_ACCESS_TOKEN` come from environment
or secret storage; never commit credentials.

### Python

```python
import base64
import os
from sdkwork_im_sdk_generated import SdkConfig, SdkworkImClient
from sdkwork_im_sdk_generated.models import (
    AckDataMessagesRequest,
    AddDataMemberRequest,
    CreateDataChannelRequest,
    PublishDataMessageRequest,
)

config = SdkConfig(base_url=os.environ["IM_BASE_URL"])
client = SdkworkImClient(config)
client.set_auth_token(os.environ["IM_AUTH_TOKEN"]).set_access_token(
    os.environ["IM_ACCESS_TOKEN"]
)

created = client.data.channels.create(
    CreateDataChannelRequest(
        name="match-room-1",
        mode="group",
        delivery_class="standard",
        allowed_protocols=["tcp", "websocket", "udp"],
        ttl_ms="60000",
    )
)
channel_id = created["data"]["item"]["channelId"]

client.data.channels.members.create(
    channel_id,
    AddDataMemberRequest(principal_id="player-2", role="member"),
)
client.data.channels.messages.create(
    channel_id,
    PublishDataMessageRequest(
        client_message_id="move-1",
        delivery_class="realtime",
        protocol="udp",
        payload=base64.b64encode(b'{"x":10,"y":20}').decode("ascii"),
    ),
)
page = client.data.channels.messages.list(channel_id, page_size=20, cursor=None)
client.data.channels.create_ack(channel_id, AckDataMessagesRequest(acked_seq="1"))
```

### Go

```go
package main

import (
    "encoding/base64"
    "encoding/json"
    "fmt"
    "os"

    im "github.com/sdkwork/im-sdk-generated"
    "github.com/sdkwork/im-sdk-generated/types"
    sdkhttp "github.com/sdkwork/im-sdk-generated/http"
)

func main() {
    cfg := sdkhttp.NewDefaultConfig(os.Getenv("IM_BASE_URL"))
    client := im.NewSdkworkImClientWithConfig(cfg)
    client.SetAuthToken(os.Getenv("IM_AUTH_TOKEN")).SetAccessToken(os.Getenv("IM_ACCESS_TOKEN"))

    created, err := client.Data.ChannelsCreate(types.CreateDataChannelRequest{
        Name:             "match-room-1",
        Mode:             types.DataChannelMode("group"),
        DeliveryClass:    types.DataDeliveryClass("standard"),
        AllowedProtocols: []types.DataTransportProtocol{"tcp", "websocket", "udp"},
        TtlMs:            "60000",
    })
    if err != nil {
        panic(err)
    }
    raw, _ := json.Marshal(created.Data)
    var payload struct {
        Item struct {
            ChannelID string `json:"channelId"`
        } `json:"item"`
    }
    _ = json.Unmarshal(raw, &payload)
    channelID := payload.Item.ChannelID

    _, err = client.Data.ChannelsMembersCreate(channelID, types.AddDataMemberRequest{
        PrincipalId: "player-2",
        Role:        "member",
    })
    if err != nil {
        panic(err)
    }
    _, err = client.Data.ChannelsMessagesCreate(channelID, types.PublishDataMessageRequest{
        ClientMessageId: "move-1",
        DeliveryClass:   types.DataDeliveryClass("realtime"),
        Protocol:        types.DataTransportProtocol("udp"),
        Payload:         base64.StdEncoding.EncodeToString([]byte(`{"x":10,"y":20}`)),
    })
    if err != nil {
        panic(err)
    }
    pageSize := 20
    _, err = client.Data.ChannelsMessagesList(channelID, &pageSize, nil)
    if err != nil {
        panic(err)
    }
    _, err = client.Data.ChannelsAck(channelID, types.AckDataMessagesRequest{AckedSeq: "1"})
    fmt.Println(channelID, err)
}
```

### Java

```java
import com.sdkwork.common.core.Types;
import com.sdkwork.im.sdk.generated.SdkworkImClient;
import com.sdkwork.im.sdk.generated.model.*;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.util.Base64;
import java.util.List;

public class DataTransferQuickstart {
    public static void main(String[] args) throws Exception {
        Types.SdkConfig config = new Types.SdkConfig(System.getenv("IM_BASE_URL"));
        SdkworkImClient client = new SdkworkImClient(config);
        client.setAuthToken(System.getenv("IM_AUTH_TOKEN"));
        client.setAccessToken(System.getenv("IM_ACCESS_TOKEN"));

        CreateDataChannelRequest create = new CreateDataChannelRequest();
        create.setName("match-room-1");
        create.setMode("group");
        create.setDeliveryClass("standard");
        create.setAllowedProtocols(List.of("tcp", "websocket", "udp"));
        create.setTtlMs("60000");
        DataChannelsCreateResponse201 created = client.getData().channelsCreate(create);
        String channelId = new ObjectMapper().valueToTree(created.getData())
            .path("item").path("channelId").asText();

        AddDataMemberRequest member = new AddDataMemberRequest();
        member.setPrincipalId("player-2");
        member.setRole("member");
        client.getData().channelsMembersCreate(channelId, member);

        PublishDataMessageRequest publish = new PublishDataMessageRequest();
        publish.setClientMessageId("move-1");
        publish.setDeliveryClass("realtime");
        publish.setProtocol("udp");
        publish.setPayload(Base64.getEncoder().encodeToString("{\"x\":10,\"y\":20}".getBytes()));
        client.getData().channelsMessagesCreate(channelId, publish);

        client.getData().channelsMessagesList(channelId, 20, null);
        AckDataMessagesRequest ack = new AckDataMessagesRequest();
        ack.setAckedSeq("1");
        client.getData().channelsAck(channelId, ack);
    }
}
```

### Kotlin

```kotlin
import com.sdkwork.common.core.SdkConfig
import com.sdkwork.im.sdk.generated.SdkworkImClient
import com.sdkwork.im.sdk.generated.*
import java.util.Base64
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val client = SdkworkImClient(SdkConfig(baseUrl = System.getenv("IM_BASE_URL")))
    client.setAuthToken(System.getenv("IM_AUTH_TOKEN"))
    client.setAccessToken(System.getenv("IM_ACCESS_TOKEN"))

    val created = client.data_.channelsCreate(
        CreateDataChannelRequest(
            name = "match-room-1",
            mode = "group",
            deliveryClass = "standard",
            allowedProtocols = listOf("tcp", "websocket", "udp"),
            ttlMs = "60000",
        )
    )
    @Suppress("UNCHECKED_CAST")
    val item = (created!!.data_ as Map<String, Any>)["item"] as Map<String, Any>
    val channelId = item["channelId"] as String

    client.data_.channelsMembersCreate(
        channelId,
        AddDataMemberRequest(principalId = "player-2", role = "member"),
    )
    client.data_.channelsMessagesCreate(
        channelId,
        PublishDataMessageRequest(
            clientMessageId = "move-1",
            deliveryClass = "realtime",
            protocol = "udp",
            payload = Base64.getEncoder().encodeToString("{\"x\":10,\"y\":20}".toByteArray()),
        ),
    )
    client.data_.channelsMessagesList(channelId, 20, null)
    client.data_.channelsAck(channelId, AckDataMessagesRequest(ackedSeq = "1"))
}
```

### C#

```csharp
using System;
using System.Text;
using System.Text.Json;
using Sdkwork.Im.Sdk.Generated;
using Sdkwork.Im.Sdk.Generated.Models;
using SDKwork.Common.Core;

var config = new SdkConfig(Environment.GetEnvironmentVariable("IM_BASE_URL")!);
var client = new SdkworkImClient(config);
client.SetAuthToken(Environment.GetEnvironmentVariable("IM_AUTH_TOKEN")!);
client.SetAccessToken(Environment.GetEnvironmentVariable("IM_ACCESS_TOKEN")!);

var created = await client.Data.ChannelsCreateAsync(new CreateDataChannelRequest
{
    Name = "match-room-1",
    Mode = "group",
    DeliveryClass = "standard",
    AllowedProtocols = new() { "tcp", "websocket", "udp" },
    TtlMs = "60000",
});
var dataElement = (JsonElement)created!.Data!;
var channelId = dataElement.GetProperty("item").GetProperty("channelId").GetString()!;

await client.Data.ChannelsMembersCreateAsync(channelId, new AddDataMemberRequest
{
    PrincipalId = "player-2",
    Role = "member",
});
await client.Data.ChannelsMessagesCreateAsync(channelId, new PublishDataMessageRequest
{
    ClientMessageId = "move-1",
    DeliveryClass = "realtime",
    Protocol = "udp",
    Payload = Convert.ToBase64String(Encoding.UTF8.GetBytes("{\"x\":10,\"y\":20}")),
});
await client.Data.ChannelsMessagesListAsync(channelId, pageSize: 20);
await client.Data.ChannelsAckAsync(channelId, new AckDataMessagesRequest { AckedSeq = "1" });
```

### Swift

```swift
import Foundation
import ImSDK
import SDKworkCommon

let config = SdkConfig(baseUrl: ProcessInfo.processInfo.environment["IM_BASE_URL"]!)
let client = SdkworkImClient(config: config)
client.setAuthToken(ProcessInfo.processInfo.environment["IM_AUTH_TOKEN"]!)
client.setAccessToken(ProcessInfo.processInfo.environment["IM_ACCESS_TOKEN"]!)

let created = try await client.data.channelsCreate(
    body: CreateDataChannelRequest(
        name: "match-room-1",
        mode: "group",
        deliveryClass: "standard",
        allowedProtocols: ["tcp", "websocket", "udp"],
        ttlMs: "60000"
    )
)
let envelope = created?.data as? [String: Any]
let channelId = (envelope?["item"] as? [String: Any])?["channelId"] as? String ?? ""

_ = try await client.data.channelsMembersCreate(
    channelId: channelId,
    body: AddDataMemberRequest(principalId: "player-2", role: "member")
)
_ = try await client.data.channelsMessagesCreate(
    channelId: channelId,
    body: PublishDataMessageRequest(
        clientMessageId: "move-1",
        deliveryClass: "realtime",
        protocol_: "udp",
        payload: Data("{\"x\":10,\"y\":20}".utf8).base64EncodedString()
    )
)
_ = try await client.data.channelsMessagesList(channelId: channelId, pageSize: 20)
_ = try await client.data.channelsAck(
    channelId: channelId,
    body: AckDataMessagesRequest(ackedSeq: "1")
)
```

### Flutter / Dart

```dart
import 'dart:convert';
import 'package:im_sdk_generated/im_sdk_generated.dart';

Future<void> main() async {
  final client = SdkworkImClient.withBaseUrl(
    baseUrl: const String.fromEnvironment('IM_BASE_URL', defaultValue: 'http://127.0.0.1:28080'),
  );
  client.setAuthToken('...');
  client.setAccessToken('...');

  final created = await client.data.channelsCreate(
    CreateDataChannelRequest(
      name: 'match-room-1',
      mode: 'group',
      deliveryClass: 'standard',
      allowedProtocols: ['tcp', 'websocket', 'udp'],
      ttlMs: '60000',
    ),
  );
  final data = created?.data as Map?;
  final channelId = (data?['item'] as Map?)?['channelId'] as String;

  await client.data.channelsMembersCreate(
    channelId,
    AddDataMemberRequest(principalId: 'player-2', role: 'member'),
  );
  await client.data.channelsMessagesCreate(
    channelId,
    PublishDataMessageRequest(
      clientMessageId: 'move-1',
      deliveryClass: 'realtime',
      protocol: 'udp',
      payload: base64Encode(utf8.encode('{"x":10,"y":20}')),
    ),
  );
  await client.data.channelsMessagesList(channelId, 20);
  await client.data.channelsAck(channelId, AckDataMessagesRequest(ackedSeq: '1'));

  // Live stream lives on the composed facade: `ImSdkComposedClient.connect().data`.
  // `subscribe`, `publish` (auto-chunked above 32 KiB), `publishJson`, `pull`, `ack`,
  // and `onFrame`/`onPublished`/`onWindow`/`onAcked`/`onSubscribed`/`onError` callbacks
  // mirror the TypeScript live data client and reassemble UDP fragments with checksum checks.
}
```

### Rust

```rust
use im_sdk_generated::{
    AckDataMessagesRequest, AddDataMemberRequest, CreateDataChannelRequest,
    PublishDataMessageRequest, SdkworkConfig, SdkworkImClient,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = SdkworkImClient::new(SdkworkConfig::new(
        std::env::var("IM_BASE_URL")?,
    ))?;
    client
        .set_auth_token(std::env::var("IM_AUTH_TOKEN")?)
        .set_access_token(std::env::var("IM_ACCESS_TOKEN")?);

    let created = client
        .data()
        .channels_create(&CreateDataChannelRequest {
            name: Some("match-room-1".into()),
            mode: Some("group".into()),
            delivery_class: Some("standard".into()),
            allowed_protocols: Some(vec!["tcp".into(), "websocket".into(), "udp".into()]),
            ttl_ms: Some("60000".into()),
            ..Default::default()
        })
        .await?;
    let channel_id = created.channel_id;

    client
        .data()
        .channels_members_create(
            &channel_id,
            &AddDataMemberRequest {
                principal_id: "player-2".into(),
                role: Some("member".into()),
                ..Default::default()
            },
        )
        .await?;
    let payload_base64 = "eyJ4IjoxMCwieSI6MjB9"; // base64("{\"x\":10,\"y\":20}")
    client
        .data()
        .channels_messages_create(
            &channel_id,
            &PublishDataMessageRequest {
                client_message_id: Some("move-1".into()),
                delivery_class: Some("realtime".into()),
                protocol: Some("udp".into()),
                payload: payload_base64.into(),
                ..Default::default()
            },
        )
        .await?;
    client
        .data()
        .channels_messages_list(&channel_id, Some(20), None)
        .await?;
    client
        .data()
        .channels_ack(
            &channel_id,
            &AckDataMessagesRequest {
                acked_seq: "1".into(),
            },
        )
        .await?;
    Ok(())
}
```

## 5. Scenario Recipes

### 5.1 One-to-One Realtime Game Sync

Use a `direct` channel with the `realtime` tier and UDP preference:

1. The first peer calls create-channel with `mode: "direct"`,
   `directPeerPrincipalId`, `deliveryClass: "realtime"`, and
   `allowedProtocols: ["udp", "tcp"]`.
2. Creating the same pair again returns the existing channel; both peers are already
   members.
3. Publish player state with `protocol: "udp"`, `clientMessageId`, and a short
   `ttlMs` (for example `5000`). Realtime frames are best-effort; slow links drop
   oldest frames instead of blocking the publisher.
4. Include monotonically increasing tick/sequence fields inside your own payload if
   the game needs to detect gaps or discard stale updates.

### 5.2 Group Match Room With Reliable Recovery

Use a `group` channel with `deliveryClass: "standard"`:

1. Owner creates the channel; owner adds `member` principals through the members API.
2. Clients subscribe with `live.data.subscribe([channelId])` or pull over HTTP.
3. Each action carries a stable `clientMessageId`; retries with the same identifier
   are idempotent.
4. Clients track their last applied `seq` and ACK it with
   `client.data.ack(channelId, seq)`. After reconnect, call `listMessages` with the
   saved cursor (or no cursor to use the server-side ACK position) until
   `pageInfo.hasMore` is false.
5. Map `data_rate_limited` / HTTP 429 to a retry that honors `Retry-After` or
   `retryAfterMs`; do not tight-loop publishes.

### 5.3 Broadcast Arena Events

Use a `broadcast` channel with `deliveryClass: "realtime"`:

1. Owner creates the channel; clients self-join with
   `joinBroadcastChannel(channelId, principalId)` or the `subscribers` HTTP create call.
2. Only `owner` and `publisher` roles can publish; subscribers receive fanout.
3. Use realtime fragments for fast scoreboard/state events; send less urgent
   announcements on a `standard` or `bulk` broadcast channel.

### 5.4 Large Snapshot / Bulk Upload

- HTTP publish accepts payloads up to the configured tier/channel cap (default bulk
  cap is 4 MiB; the HTTP publish route supports the base64-expanded body).
- Live stream publish automatically chunks payloads above 32 KiB into
  `data.publish.chunk` frames and supports up to 8 MiB raw payloads on every
  transport, including UDP.
- Prefer HTTP `publishBytes`/generated `ChannelsMessagesCreate` for uploads larger
  than 8 MiB or for server-to-server batch jobs.
- Bulk messages are stored with a longer default TTL (24 hours) and isolated in a
  lower-priority per-link queue; they never evict realtime frames.

### 5.5 Game-Defined Transfer Profiles And Unified Envelope

A game customizes its data transfer capability without changing the server by
declaring a profile: `gameKey`, `scenario`, `schema`, `schemaVersion`, optional
limits/protocols, and game-owned `metadata`. The profile maps onto the generic
channel create request and four reserved channel metadata keys:

- `sdkwork.game.key`
- `sdkwork.data.scenario` (`realtime-state`, `reliable-event`,
  `bulk-snapshot`, `broadcast-announcement`)
- `sdkwork.data.schema`
- `sdkwork.data.schemaVersion`

The server validates token formats and scenario/tier/mode/protocol consistency on
create and update (for example `realtime-state` requires `deliveryClass:
"realtime"` and rejects `http`; `broadcast-announcement` requires mode `broadcast`
and `deliveryClass: "standard"`), persists the metadata, and remains completely
game-agnostic. Game payloads use one shared JSON envelope on every language and
transport:

```json
{
  "schema": "game.chess.move.v1",
  "schemaVersion": 1,
  "gameKey": "chess",
  "sentAtMs": "1735800000000",
  "payload": { "from": "e2", "to": "e4" }
}
```

TypeScript exposes `createGameChannel`, `publishGameJson`,
`resolveImDataGameProfile`, `createImGameDataEnvelope`,
`parseImGameDataEnvelope`, and `IM_DATA_PROFILE_METADATA_KEYS`. Flutter exposes
`ImDataGameProfile`, `resolveImDataGameProfile`,
`createImDataGameChannelRequest`, `createImGameDataEnvelope`, and
`parseImGameDataEnvelope`. Other SDK workspaces include equivalent profile and
envelope helpers in their complete demo sources. See the
[game scenarios guide](im-data-transfer-game-scenarios.md) for all scenario
recipes, profile rules, high-cohesion/low-coupling boundaries, and copy-ready
examples.

## 6. Error Handling And Retry Policy

| Error code | Typical HTTP status | Client action |
| --- | --- | --- |
| `data_channel_not_found` | 404 | Channel was deleted or is outside caller scope; stop retrying |
| `data_channel_access_denied` | 403 | Membership/role missing; refresh memberships or owner grants |
| `data_request_invalid` | 400 | Fix payload/protocol/metadata/cursor; do not retry unchanged |
| `data_payload_too_large` | 413 | Reduce payload or raise channel/tier cap within server config |
| `data_rate_limited` | 429 | Retry after `Retry-After` / `retryAfterMs` with jitter |
| `data_capacity_exceeded` | 503 | Backoff; tenant/node/member limit reached |
| `data_fragment_invalid` | 400 | Restart the chunked upload with a new `uploadId` |
| `data_internal_error` | 500 | Bounded exponential backoff with jitter; surface trace id |

If a UDP data command returns `data_request_invalid` after a network change, re-run
the CCP `auth_bind` handshake to refresh the address-bound UDP session token before
retrying data commands.

Rules:

- Respect `traceId` for support/debugging; never invent or override trace headers.
- Retries for create-channel, publish, and ACK are safe with stable client message
  ids and server-side idempotency.
- Never log payloads containing user secrets or tokens; auth tokens must only be
  stored in credential providers/token managers.

## 7. Pagination, Limits, And Runtime Knobs

- List endpoints use opaque cursors with `page_size`: default 20, maximum 200.
- Channel member listing follows the same cursor pagination and is ordered by role
  rank then principal id.
- Pull defaults to 20 messages per page, maximum 200.
- Each link may subscribe to at most 1,024 channels per `data.subscribe`.
- IDs are 1..128 bytes without control characters; principal kinds are 1..64 bytes.
- Server-side tuning environment variables are defined in
  [`specs/IM_DATA_TRANSFER_SPEC.md`](../../../specs/IM_DATA_TRANSFER_SPEC.md) section 9,
  including rate-limit buckets and metric scope caps.

## 8. Live CCP Wire Reference For Remaining SDKs

When an application needs the low-latency stream path outside the TypeScript and
Flutter composed clients, use the CCP protocol definition in
[`specs/IM_DATA_TRANSFER_SPEC.md`](../../../specs/IM_DATA_TRANSFER_SPEC.md) section 5:

- Commands: `data.subscribe`, `data.publish`, `data.publish.chunk`, `data.pull`,
  `data.ack`
- Events: `data.subscribed`, `data.published`, `data.publish.chunk_ack`,
  `data.frame`, `data.window`, `data.fragment`, `data.acked`, and `error`
- UDP additionally requires the short-lived `dataSessionToken` issued in the
  `auth_ok` CCP control frame and uses the `ccp/udp/1` binding.

For standard/bulk recovery paths in languages without a live composer, the generated
HTTP API plus cursor pull and ACK is fully supported and avoids implementing a stream
transport.

## 9. Third-Party Integration Checklist

1. Select package and language workspace from the SDK matrix and install the consumer
   package (or generated transport for workspaces that are not yet separately
   published).
2. Configure one credential mode only; pass credentials through the SDK constructor
   or token manager. Do not add auth headers per call.
3. Provision channel mode, delivery class, TTL, protocol allow-list, and retention
   policy up front; update channel policy only through the owner API.
4. Use the provided encoding helpers: base64 payloads for HTTP, SDK live helpers for
   streams, string int64 values everywhere.
5. Implement error handling for `data_rate_limited`, `data_fragment_invalid`,
   `data_channel_not_found`, and access-denied responses.
6. Persist the last applied `seq` per channel and run pull + ACK after reconnects or
   app restarts for standard/bulk channels.
7. For games, send ephemeral state on `realtime` and durable state/actions on
   `standard`; do not rely on realtime for audit or replay.
8. Run the verification commands below before release.

```bash
node sdks/sdkwork-im-sdk/bin/verify-sdk.mjs
node sdks/sdkwork-im-sdk/bin/generate-sdk.mjs   # only after contract changes; never hand-edit generated output
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .
node ../sdkwork-specs/tools/check-pagination.mjs --workspace .
```

## 10. Complete Per-Language Game Demos

Each SDK language workspace ships a complete demo that resolves the four game
scenarios, maps them to the generic channel policy, publishes the uniform game
envelope, pulls and validates retained envelopes, ACKs delivery, and deletes its
demo channels. TypeScript and Flutter also demonstrate the live CCP stream path
(`IM_ENABLE_LIVE=1`).

| Language | Demo source |
| --- | --- |
| TypeScript | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/demo/data_transfer_game_demo.ts` |
| Flutter / Dart | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/composed/im_sdk_composed/example/data_transfer_game_demo.dart` |
| Python | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/demo/data_transfer_game_demo.py` |
| Java | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/demo/DataTransferGameDemo.java` |
| Kotlin | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-kotlin/demo/DataTransferGameDemo.kt` |
| Rust | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-rust/demo/src/main.rs` (standalone Cargo crate) |
| Go | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-go/demo/main.go` |
| C# | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-csharp/demo/DataTransferGameDemo.cs` |
| Swift | `sdks/sdkwork-im-sdk/sdkwork-im-sdk-swift/demo/DataTransferGameDemo.swift` |

Each demo directory contains a `README.md` with run commands and environment
variables (`IM_BASE_URL`, `IM_AUTH_TOKEN`, `IM_ACCESS_TOKEN`,
`IM_DEMO_PEER_ID`, optional `IM_GAME_KEY`).

## 11. Related Documents

- [IM data transfer developer guide](../im-data-transfer.md)
- [IM data transfer game scenarios and custom profiles](im-data-transfer-game-scenarios.md)
- [Data transfer specification](../../../specs/IM_DATA_TRANSFER_SPEC.md)
- [Data transfer architecture decision](../../architecture/decisions/ADR-20270102-im-data-transfer-engine.md)
- [IM API reference](../../api-reference.md)
- [SDK family README](../../../sdks/sdkwork-im-sdk/README.md)
- [SDK family agent integration guide](../../../sdks/sdkwork-im-sdk/AGENTS.md)
- [SDK capability index](../../../sdks/sdkwork-im-sdk/sdk-capabilities.json)
- [SDK integration skill](../../../sdks/sdkwork-im-sdk/skills/im-sdk-integration/SKILL.md)
- [Generated OpenAPI authority](../../../apis/open-api/im/sdkwork-im-im.openapi.yaml)
