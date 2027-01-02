# sdkwork-im-sdk (Python)

Professional Python SDK for SDKWork API.

## Installation

```bash
pip install sdkwork-im-sdk-generated
```

## Quick Start

```python
from sdkwork_im_sdk_generated import SdkworkImClient, SdkConfig

config = SdkConfig(
    base_url="http://127.0.0.1:18089",
)

client = SdkworkImClient(config)
client.set_api_key("your-api-key")

# Use the SDK
result = client.cloud.cloud_client.me.retrieve()
```

## Authentication Modes (Mutually Exclusive)

Choose exactly one mode for the same client instance.

### Mode A: API Key

```python
config = SdkConfig(base_url="http://127.0.0.1:18089")
client = SdkworkImClient(config)
client.set_api_key("your-api-key")
# Sends: X-API-Key: <apiKey>
```

### Mode B: Dual Token

```python
config = SdkConfig(base_url="http://127.0.0.1:18089")
client = SdkworkImClient(config)
client.set_auth_token("your-auth-token")
client.set_access_token("your-access-token")
# Sends:
# Authorization: Bearer <authToken>
# Access-Token: <accessToken>
```

> Do not call `set_api_key(...)` together with `set_auth_token(...)` + `set_access_token(...)` on the same client.

## Configuration (Non-Auth)

```python
from sdkwork_im_sdk_generated import SdkworkImClient, SdkConfig

config = SdkConfig(
    base_url="http://127.0.0.1:18089",
)

client = SdkworkImClient(config)
client.set_header('X-Custom-Header', 'value')
```

## API Modules

- `client.presence` - presence API
- `client.realtime` - realtime API
- `client.calls` - calls API
- `client.social` - social API
- `client.chat` - chat API
- `client.spaces` - spaces API
- `client.cloud` - cloud API
- `client.data` - data API

## Usage Examples

### presence

```python
# Retrieve current principal presence
result = client.presence.me.list()
print(result)
```

### realtime

```python
# List pending realtime events
params = {
    'page_size': 1,
    'cursor': 'cursor',
}
result = client.realtime.events.list(params)
print(result)
```

### calls

```python
# Create an IM call signaling session
body = {
    'rtcSessionId': 'rtcSessionId',
    'conversationId': 'conversationId',
    'rtcMode': 'rtcMode',
}
result = client.calls.sessions.create(body)
print(result)
```

### social

```python
# Retrieve pending incoming friend request count
result = client.social.friend_requests.pending.count.list()
print(result)
```

### chat

```python
# List active rooms for the caller tenant and organization
params = {
    'cursor': 'cursor',
    'page_size': 2,
}
result = client.chat.rooms.list(params)
print(result)
```

### spaces

```python
# List spaces
params = {
    'page_size': 1,
    'cursor': 'cursor',
}
result = client.spaces.list(params)
print(result)
```

### cloud

```python
# Retrieve the current application user
result = client.cloud.cloud_client.me.retrieve()
print(result)
```

### data

```python
# Retrieve data transfer runtime statistics
result = client.data.stats.list()
print(result)
```

## Error Handling

```python
try:
    client.cloud.cloud_client.me.retrieve()
except Exception as error:
    print(f"Error: {error}")
```

## Publishing

This SDK includes cross-platform publish scripts in `bin/`:
- `bin/publish-core.mjs`
- `bin/publish.sh`
- `bin/publish.ps1`

### Check

```bash
./bin/publish.sh --action check
```

### Publish

```bash
./bin/publish.sh --action publish --channel release
```

```powershell
.\bin\publish.ps1 --action publish --channel test --dry-run
```

> Set `PYPI_TOKEN` for release (or `TEST_PYPI_TOKEN` for test channel).

## License

MIT

## Regeneration Contract

- HTTP/OpenAPI generator-owned files are tracked in `.sdkwork/sdkwork-generator-manifest.json`.
- HTTP/OpenAPI generation also writes `.sdkwork/sdkwork-generator-changes.json` so automation can inspect created, updated, deleted, unchanged, scaffolded, and backed-up files plus the classified impact areas, verification plan, and execution decision for the latest generation.
- HTTP/OpenAPI apply mode also writes `.sdkwork/sdkwork-generator-report.json` with the full execution report, including `schemaVersion`, `generator`, stable artifact paths, and the execution handoff commands that match CLI `--json` output.
- CLI JSON output also includes an execution handoff with concrete next commands, including reviewed apply commands for dry-run flows.
- Put HTTP/OpenAPI hand-written wrappers, adapters, and orchestration in `custom/`.
- Files scaffolded under `custom/` are created once and preserved across HTTP/OpenAPI regenerations.
- If an HTTP/OpenAPI generated-owned file was modified locally, its previous content is copied to `.sdkwork/manual-backups/` before overwrite or removal.
- RPC SDK source workspaces use convention-first evidence by default: RPC SDK family naming, language workspace naming, `rpc/*.manifest.json`, proto source references, generated client source, and native package manifests.
- Use `sdkgen inspect --protocol rpc` to verify RPC convention evidence. Request persisted generator evidence only with `--emit-control-plane` for release, CI, audit, or migration workflows; evidence paths are derived by generator convention.
