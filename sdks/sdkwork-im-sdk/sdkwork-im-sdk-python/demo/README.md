# Python Data Transfer Game Demo

Status: active
Owner: `sdkwork-im`
Package: `sdkwork-im-sdk`

This complete demo uses the generated Python transport SDK to run the shared
game data transfer contract end to end:

- `GameDataProfile` is the Python equivalent of the TypeScript/Flutter game
  profile helper: it validates `game_key`/`schema`, applies scenario defaults
  (`realtime-state`, `reliable-event`, `bulk-snapshot`,
  `broadcast-announcement`), writes the four reserved channel metadata keys, and
  builds the generic channel create request.
- `GameDataProfile.envelope()` and `parse_envelope()` implement the uniform
  JSON envelope shared with every other SDK demo.
- `main()` creates direct, group, bulk, and broadcast channels, publishes
  envelopes through the generated `data.channels.messages.create` API, pulls
  and verifies retained envelopes, ACKs the latest sequence, and deletes the
  demo channels.

## Run

```bash
cd sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/generated/server-openapi
python -m pip install -e .
cd ../..
IM_BASE_URL=http://127.0.0.1:28080 \
IM_AUTH_TOKEN=... \
IM_ACCESS_TOKEN=... \
IM_DEMO_PEER_ID=2 \
python demo/data_transfer_game_demo.py
```

Static check without installing the generated package:

```bash
python -m py_compile sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/demo/data_transfer_game_demo.py
```

The generated HTTP methods return the decoded SDKWork response mapping
(`{"code": 0, "data": {"item": ...}, "traceId": "..."}`); the demo accesses
`response["data"]["item"]` accordingly.
