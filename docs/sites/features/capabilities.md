# Capabilities

Implementation-aligned capability map for the current Sdkwork IM repository.

## Conversation and messaging

| Area | Notes | Reference |
| --- | --- | --- |
| Conversations | Standard conversations, agent dialogs, handoffs, system channels | `crates/sdkwork-api-im-standalone-gateway`, `services/comms-conversation-service` |
| Rooms | Live, chat, and game room binding with enter/leave orchestration, custom `maxMembers`, and bounded per-room message rate limits | `services/comms-conversation-service` |
| Game communication | Match/team/lobby/guild/world rooms, game move/quick-chat/emote/system-notice `DataPart` schemas, and tiered realtime data channels with per-channel subscriber fanout | `services/session-gateway`, `crates/sdkwork-im-data-transfer`, [Game chat solution guide](../../guides/game-chat-solution.md) |
| Membership | List, add, remove, transfer owner, change role, leave | OpenAPI `/im/v3/api/chat/*` |
| Messages | Send, edit, recall, message history reads | `services/sdkwork-comms-conversation-service` |
| Conversation reads | Inbox, conversation summary, member state, read cursor | `services/sdkwork-comms-conversation-service` backed by normalized PostgreSQL tables |

## Realtime

| Area | Notes | Reference |
| --- | --- | --- |
| Presence | Heartbeat and current presence | `services/session-gateway` |
| Realtime delivery | Subscription sync, websocket upgrade | `services/session-gateway`, `crates/sdkwork-api-im-standalone-gateway` |

## Media, streams, calls

| Area | Reference |
| --- | --- |
| Media | `services/media-service` |
| Streams | `services/streaming-service` |
| Calls | `services/im-calls-service` |

## Platform surfaces

| Area | Reference |
| --- | --- |
| Notifications | `services/notification-service` |
| Automation | `services/automation-service` |
| Audit / Ops | `services/audit-service`, `services/ops-service` |

## Entry point

Development stack: `pnpm dev` with application ingress at `http://127.0.0.1:18079`.
