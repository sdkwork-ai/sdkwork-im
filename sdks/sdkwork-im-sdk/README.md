# SDKWork IM SDK

`sdkwork-im-sdk` is the Sdkwork IM standard IM SDK family for `/im/v3/api`.
Runtime schema discovery uses `/im/v3/openapi.json`.

The family owns the open IM runtime surface: client route presence, realtime
subscription bootstrap, social friend/contact flows, conversations, messages,
streams, and IM-backed RTC session state. App-business routes,
backend/operator routes, appbase identity, Drive file lifecycle, and provider RTC
SDK behavior are dependency capabilities and must not be regenerated into this
family.

The TypeScript family is layered:

- `sdkwork-im-sdk-generated-typescript` is the generator-owned HTTP transport id.
- `@sdkwork/im-sdk` is the authored app-facing consumer package.
- The websocket adapter is authored under `sdkwork-im-sdk-typescript/src` because
  websocket transport is not generated HTTP output.

## Structure

| Path | Ownership |
| --- | --- |
| `openapi/sdkwork-im-im.openapi.yaml` | Owner-only authority OpenAPI for `/im/v3/api` |
| `openapi/sdkwork-im-im.sdkgen.yaml` | Derived HTTP generator input |
| `openapi/sdkwork-im-im.flutter.sdkgen.yaml` | Flutter-compatible derived generator input |
| `sdkwork-im-sdk-*/generated/server-openapi` | Generator-owned transport SDK output |
| `sdkwork-im-sdk-typescript/src` | Authored TypeScript composed facade and websocket adapter |

## Websocket Contract

`/im/v3/api/realtime/ws` is intentionally excluded from generated HTTP SDK input
and is implemented by the authored TypeScript realtime adapter. The adapter negotiates
CCP WebSocket subprotocol `sdkwork-im.ccp.ws.v1`, completes the CCP control handshake,
sends `subscriptions.sync` only after the connection enters the `ready` phase, decodes
inbound CCP business payloads into conversation message callbacks, and acknowledges
delivery with `events.ack`.

Browser runtimes use `globalThis.WebSocket` and depend on gateway/session
AppContext for websocket authentication. Node, Tauri, tests, and other hosts can
inject `ImSdkClientOptions.webSocketFactory`; the SDK passes resolved
`Authorization`, `Access-Token`, and SDKWork context headers to that factory.
Auth tokens must not be placed in websocket subprotocol names.

## Generation

```bash
node sdks/sdkwork-im-sdk/bin/generate-sdk.mjs
```

Generate a single language during focused development:

```bash
node sdks/sdkwork-im-sdk/bin/generate-sdk.mjs --language typescript
```

Use `--fixed-sdk-version` for release-pinned generation. Do not hand-edit files
under `generated/server-openapi`; update the OpenAPI authority or composed source
and regenerate.

## Verification

```bash
node sdks/sdkwork-im-sdk/bin/verify-sdk.mjs
```

Use `--language typescript` only for narrow TypeScript facade work. Full family
verification covers TypeScript, Flutter, Rust, Java, C#, Swift, Kotlin, Go, and
Python generated outputs.

## Dependency Boundary

`sdkDependencies` is explicit and empty for this SDK family. Consumers compose
other standard SDK families directly:

- `sdkwork-im-app-sdk` depends on `sdkwork-im-sdk` for IM runtime capability.
- `sdkwork-im-app-sdk` depends on `sdkwork-rtc-sdk` for provider RTC runtime.
- Appbase identity/session APIs stay in `sdkwork-appbase-*` SDK families.

Generated transport must not import dependency SDK packages.

## Game Chat Quick Start

All nine generated transports include room management (`chat.rooms.list/
create/retrieve/update/enter/leave/dissolve` and `chat.rooms.messages.list/
create`) plus IM Cloud game rooms (`cloud.cloudGameRooms.list/create/retrieve/
update/delete`, `cloud.cloudClient.gameRooms.list/join/leave`).

The TypeScript consumer facade adds first-class helpers so game services and
clients do not hand-assemble DataParts:

```ts
import {
  IM_GAME_QUICK_CHAT_SCHEMA,
  createCloudAppUserClient,
  createCloudServerClient,
  createSdkworkIamClient,
} from '@sdkwork/im-sdk';

// Game server / IAM client
const client = createSdkworkIamClient({ baseUrl, authToken, accessToken });
const room = await client.rooms.create({
  roomId: 'match-42',
  roomKind: 'game',
  maxMembers: 4,
});
await client.rooms.enter('match-42');
await client.rooms.postGameQuickChat('match-42', 'attack_mid', {
  locale: 'en-US',
  clientMsgId: 'match-42:p1:1',
});
await client.rooms.postGameEmote('match-42', 'gg', { clientMsgId: 'match-42:p1:2' });
await client.rooms.postGameSystemNotice('match-42', 'Match starting', {
  noticeId: 'match_start',
});
const history = await client.rooms.messages.list('match-42', { pageSize: 20 });
await client.rooms.update('match-42', { maxMembers: 2 });
await client.rooms.dissolve('match-42');

// IM Cloud application server: tenant/application game room lifecycle
const server = createCloudServerClient({ baseUrl, serverKey });
const cloudRoom = await server.createGameRoom({
  gameId: 'chess',
  name: 'Lobby 1',
  ownerUserId: 'owner',
  memberUserIds: ['player'],
  maxMembers: '8',
});

// IM Cloud application user: join/leave and chat
const player = createCloudAppUserClient({ baseUrl, appUserToken });
await player.joinGameRoom(cloudRoom.roomId);
await player.sendMessage(cloudRoom.conversationId, {
  messageType: 'text',
  payload: { text: 'gg' },
});
```

Flutter composed SDK exports `createImGameQuickChatMessage`,
`createImGameEmoteMessage`, `createImGameSystemNoticeMessage`,
`createImGameMoveMessage`, and `ImSdkComposedClient` extension methods
`postGameQuickChat`, `postGameEmote`, `postGameSystemNotice`, and
`postGameMove`. Game data channel profiles remain available through the same
composed facade (`ImDataGameProfile` / `resolveImDataGameProfile`).

## Voice Calls And Voice Messages

All generated language SDKs expose the IM call-signaling operations under
`calls.sessions.*` (create, retrieve, invite, accept, reject, end, signals
list/create, participant credential issue/refresh). The
`/im/v3/api/chat/conversations/{conversationId}/messages` message API carries
voice messages as media messages; audio uploads use the composed Drive uploader.

The TypeScript consumer facade exposes `client.calls.start/invite/accept/reject/
end/sendSignal/listSignals/issueParticipantCredential/refreshParticipantCredential/
subscribe`. Media runtime (capture, codecs, device mixing, voice engines and
provider selection) is owned by `sdkwork-rtc`; `sdkwork-im` must not bundle or
reimplement an RTC/voice provider SDK. See `docs/guides/game-chat-solution.md`
section 4.6 for the game voice integration model.

## Recovery Baseline

The realtime compatibility matrix for `sdkwork-im-sdk` is part of this SDK
boundary. The websocket protocol baseline includes `ccp/ws/1`, `payload.json`,
and bearer token authentication through trusted host runtimes.

Recovery vocabulary is frozen for SDK consumers:

- `session.disconnect`
- `realtime.overload`
- `goaway`
- `resume fallback`
- `4001`
- `reconnect_required`
- `pull-only`
- `events.pull`

## Release Snapshot Boundary

This workspace inherits the current SDK release snapshot from
`artifacts/releases/wave-d-2026-04-08/sdk-release-catalog.json`.

- `state = template_only_pending_generation`
- `generationStatus = generated`
- `releaseStatus = not_published`
- `plannedVersion = null`
- `versionStatus = version_unassigned_pending_freeze`
- `versionDecisionSourcePath = null`

The release catalog remains the machine-readable source of truth:
`sdk-release-catalog.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=b08bd1f82059e9504f7f644710ce806b3511d6b247c6afa99f9fec66dabf81c2 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork IM SDK |
| SDK family | `sdkwork-im-sdk` |
| SDK owner | `sdkwork-im` |
| API authority | `sdkwork-im.im` |
| Surface | `open-api` |
| API prefix | `/im/v3/api` |
| Protocol | `http-openapi` |
| Auth | anonymous, api-key-or-dual-token |
| Primary client | `SdkworkImClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `presence` | `heartbeat` | `POST /im/v3/api/presence/heartbeat` | api-key-or-dual-token | `presence.heartbeat` | Publish current client route presence heartbeat |
| `presence.me` | `retrieve` | `GET /im/v3/api/presence/me` | api-key-or-dual-token | `presence.me.retrieve` | Retrieve current principal presence |
| `realtime.subscriptions` | `sync` | `POST /im/v3/api/realtime/subscriptions/sync` | api-key-or-dual-token | `realtime.subscriptions.sync` | Sync realtime subscription targets |
| `realtime.ws` | `retrieve` | `GET /im/v3/api/realtime/ws` | anonymous | `realtime.ws.retrieve` | Retrieve the IM realtime websocket handshake |
| `realtime.events` | `ack` | `POST /im/v3/api/realtime/events/ack` | api-key-or-dual-token | `realtime.events.ack` | Acknowledge realtime events |
| `realtime.events` | `list` | `GET /im/v3/api/realtime/events` | api-key-or-dual-token | `realtime.events.list` | List pending realtime events |
| `calls.sessions` | `create` | `POST /im/v3/api/calls/sessions` | api-key-or-dual-token | `calls.sessions.create` | Create an IM call signaling session |
| `calls.sessions` | `retrieve` | `GET /im/v3/api/calls/sessions/{rtcSessionId}` | api-key-or-dual-token | `calls.sessions.retrieve` | Retrieve IM call signaling session state |
| `calls.sessions` | `invite` | `POST /im/v3/api/calls/sessions/{rtcSessionId}/invite` | api-key-or-dual-token | `calls.sessions.invite` | Invite participants into an IM call signaling session |
| `calls.sessions` | `accept` | `POST /im/v3/api/calls/sessions/{rtcSessionId}/accept` | api-key-or-dual-token | `calls.sessions.accept` | Accept an IM call signaling session |
| `calls.sessions` | `reject` | `POST /im/v3/api/calls/sessions/{rtcSessionId}/reject` | api-key-or-dual-token | `calls.sessions.reject` | Reject an IM call signaling session |
| `calls.sessions` | `end` | `POST /im/v3/api/calls/sessions/{rtcSessionId}/end` | api-key-or-dual-token | `calls.sessions.end` | End an IM call signaling session |
| `calls.sessions.signals` | `list` | `GET /im/v3/api/calls/sessions/{rtcSessionId}/signals` | api-key-or-dual-token | `calls.sessions.signals.list` | List IM call signaling events |
| `calls.sessions.signals` | `create` | `POST /im/v3/api/calls/sessions/{rtcSessionId}/signals` | api-key-or-dual-token | `calls.sessions.signals.create` | Post an IM call signaling event |
| `calls.sessions.credentials` | `create` | `POST /im/v3/api/calls/sessions/{rtcSessionId}/credentials` | api-key-or-dual-token | `calls.sessions.credentials.create` | Issue an RTC media participant credential for an IM call |
| `calls.sessions.credentials` | `refresh` | `POST /im/v3/api/calls/sessions/{rtcSessionId}/credentials/refresh` | api-key-or-dual-token | `calls.sessions.credentials.refresh` | Refresh an expiring RTC media participant credential |
| `social.users` | `list` | `GET /im/v3/api/social/users` | api-key-or-dual-token | `social.users.list` | Search social users |
| `social.users.profile` | `retrieve` | `GET /im/v3/api/social/users/{userId}/profile` | api-key-or-dual-token | `social.users.profile.retrieve` | Retrieve a social user profile |
| `social.users.profile` | `update` | `PATCH /im/v3/api/social/users/{userId}/profile` | api-key-or-dual-token | `social.users.profile.update` | Update the authenticated user profile |
| `social.users.settings` | `retrieve` | `GET /im/v3/api/social/users/{userId}/settings` | api-key-or-dual-token | `social.users.settings.retrieve` | Retrieve social user settings |
| `social.users.settings` | `update` | `PATCH /im/v3/api/social/users/{userId}/settings` | api-key-or-dual-token | `social.users.settings.update` | Update social user settings |
| `social.friendships` | `list` | `GET /im/v3/api/social/friendships` | api-key-or-dual-token | `social.friendships.list` | List friendships of the authenticated user |
| `social.directChats` | `list` | `GET /im/v3/api/social/direct_chats` | api-key-or-dual-token | `social.directChats.list` | List direct chats of the authenticated user |
| `social.directChats` | `retrieve` | `GET /im/v3/api/social/direct_chats/{directChatId}` | api-key-or-dual-token | `social.directChats.retrieve` | Retrieve a direct chat |
| `social.friendRequests` | `list` | `GET /im/v3/api/social/friend_requests` | api-key-or-dual-token | `social.friendRequests.list` | List friend requests |
| `social.friendRequests` | `create` | `POST /im/v3/api/social/friend_requests` | api-key-or-dual-token | `social.friendRequests.create` | Create a friend request |
| `social.friendRequests.pending.count` | `retrieve` | `GET /im/v3/api/social/friend_requests/pending/count` | api-key-or-dual-token | `social.friendRequests.pending.count.retrieve` | Retrieve pending incoming friend request count |
| `social.friendRequests` | `accept` | `POST /im/v3/api/social/friend_requests/{friendRequestId}/accept` | api-key-or-dual-token | `social.friendRequests.accept` | Accept a friend request |
| `social.friendRequests` | `decline` | `POST /im/v3/api/social/friend_requests/{friendRequestId}/decline` | api-key-or-dual-token | `social.friendRequests.decline` | Decline a friend request |
| `social.friendRequests` | `cancel` | `POST /im/v3/api/social/friend_requests/{friendRequestId}/cancel` | api-key-or-dual-token | `social.friendRequests.cancel` | Cancel a friend request |
| `social.friendships` | `remove` | `POST /im/v3/api/social/friendships/{friendshipId}/remove` | api-key-or-dual-token | `social.friendships.remove` | Remove a friendship |
| `social.userBlocks` | `list` | `GET /im/v3/api/social/user_blocks` | api-key-or-dual-token | `social.userBlocks.list` | List user blocks created by the authenticated user |
| `social.userBlocks` | `create` | `POST /im/v3/api/social/user_blocks` | api-key-or-dual-token | `social.userBlocks.create` | Block a social user |
| `social.userBlocks` | `delete` | `DELETE /im/v3/api/social/user_blocks/{blockId}` | api-key-or-dual-token | `social.userBlocks.delete` | Release a social user block |
| `social.contacts.tags` | `list` | `GET /im/v3/api/social/contacts/tags` | api-key-or-dual-token | `social.contacts.tags.list` | List contact tags |
| `social.contacts.tags` | `create` | `POST /im/v3/api/social/contacts/tags` | api-key-or-dual-token | `social.contacts.tags.create` | Create a contact tag |
| `social.contacts.tags` | `update` | `PATCH /im/v3/api/social/contacts/tags/{tagId}` | api-key-or-dual-token | `social.contacts.tags.update` | Update a contact tag |
| `social.contacts.tags` | `delete` | `DELETE /im/v3/api/social/contacts/tags/{tagId}` | api-key-or-dual-token | `social.contacts.tags.delete` | Delete a contact tag |
| `social.contacts.recommendations` | `create` | `POST /im/v3/api/social/contacts/{targetUserId}/recommendations` | api-key-or-dual-token | `social.contacts.recommendations.create` | Create a contact recommendation |
| `social.contacts.preferences` | `retrieve` | `GET /im/v3/api/social/contacts/{targetUserId}/preferences` | api-key-or-dual-token | `social.contacts.preferences.retrieve` | Retrieve contact preferences |
| `social.contacts.preferences` | `update` | `PATCH /im/v3/api/social/contacts/{targetUserId}/preferences` | api-key-or-dual-token | `social.contacts.preferences.update` | Update contact preferences |
| `social.contacts` | `list` | `GET /im/v3/api/social/contacts` | api-key-or-dual-token | `social.contacts.list` | List social contacts |
| `chat.inbox` | `list` | `GET /im/v3/api/chat/inbox` | api-key-or-dual-token | `chat.inbox.list` | List current inbox window |
| `chat.me.welcome` | `ensure` | `POST /im/v3/api/chat/me/welcome/ensure` | api-key-or-dual-token | `chat.me.welcome.ensure` | Ensure the current user received the system-agent Welcome message |
| `chat.conversations` | `create` | `POST /im/v3/api/chat/conversations` | api-key-or-dual-token | `chat.conversations.create` | Create a conversation |
| `chat.conversations.agentDialogs` | `create` | `POST /im/v3/api/chat/conversations/agent_dialogs` | api-key-or-dual-token | `chat.conversations.agentDialogs.create` | Create an agent dialog |
| `chat.conversations.agentHandoffs` | `create` | `POST /im/v3/api/chat/conversations/agent_handoffs` | api-key-or-dual-token | `chat.conversations.agentHandoffs.create` | Create an agent handoff |
| `chat.conversations.systemChannels` | `create` | `POST /im/v3/api/chat/conversations/system_channels` | api-key-or-dual-token | `chat.conversations.systemChannels.create` | Create a system channel |
| `chat.conversations.threads` | `create` | `POST /im/v3/api/chat/conversations/threads` | api-key-or-dual-token | `chat.conversations.threads.create` | Create a thread conversation |
| `chat.conversations.directChats.bindings` | `create` | `POST /im/v3/api/chat/conversations/direct_chats/bindings` | api-key-or-dual-token | `chat.conversations.directChats.bindings.create` | Create a direct chat conversation binding |
| `chat.conversations.sharedChannelLinks` | `sync` | `POST /im/v3/api/chat/conversations/shared_channel_links/sync` | api-key-or-dual-token | `chat.conversations.sharedChannelLinks.sync` | Sync a shared-channel linked member into a conversation |
| `chat.conversations.agentHandoff` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/agent_handoff` | api-key-or-dual-token | `chat.conversations.agentHandoff.retrieve` | Retrieve agent handoff state |
| `chat.conversations.agentHandoff` | `accept` | `POST /im/v3/api/chat/conversations/{conversationId}/agent_handoff/accept` | api-key-or-dual-token | `chat.conversations.agentHandoff.accept` | Accept agent handoff |
| `chat.conversations.agentHandoff` | `resolve` | `POST /im/v3/api/chat/conversations/{conversationId}/agent_handoff/resolve` | api-key-or-dual-token | `chat.conversations.agentHandoff.resolve` | Resolve agent handoff |
| `chat.conversations.agentHandoff` | `close` | `POST /im/v3/api/chat/conversations/{conversationId}/agent_handoff/close` | api-key-or-dual-token | `chat.conversations.agentHandoff.close` | Close agent handoff |
| `chat.conversations` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}` | api-key-or-dual-token | `chat.conversations.retrieve` | Retrieve conversation summary |
| `chat.conversations.members` | `list` | `GET /im/v3/api/chat/conversations/{conversationId}/members` | api-key-or-dual-token | `chat.conversations.members.list` | List conversation members |
| `chat.conversations.members.current` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/members/current` | api-key-or-dual-token | `chat.conversations.members.current.retrieve` | Retrieve the current conversation member |
| `chat.conversations.agents` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/agents` | api-key-or-dual-token | `chat.conversations.agents.retrieve` | Retrieve assigned group agents |
| `chat.conversations.agents` | `update` | `PUT /im/v3/api/chat/conversations/{conversationId}/agents` | api-key-or-dual-token | `chat.conversations.agents.update` | Update assigned group agents |
| `chat.conversations.binding` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/binding` | api-key-or-dual-token | `chat.conversations.binding.retrieve` | Retrieve the business binding of a conversation |
| `chat.conversations.members` | `add` | `POST /im/v3/api/chat/conversations/{conversationId}/members/add` | api-key-or-dual-token | `chat.conversations.members.add` | Add a conversation member |
| `chat.conversations.members` | `remove` | `POST /im/v3/api/chat/conversations/{conversationId}/members/remove` | api-key-or-dual-token | `chat.conversations.members.remove` | Remove a conversation member |
| `chat.conversations.members` | `transferOwner` | `POST /im/v3/api/chat/conversations/{conversationId}/members/transfer_owner` | api-key-or-dual-token | `chat.conversations.members.transferOwner` | Transfer conversation owner |
| `chat.conversations.members` | `changeRole` | `POST /im/v3/api/chat/conversations/{conversationId}/members/change_role` | api-key-or-dual-token | `chat.conversations.members.changeRole` | Change conversation member role |
| `chat.conversations.members` | `leave` | `POST /im/v3/api/chat/conversations/{conversationId}/members/leave` | api-key-or-dual-token | `chat.conversations.members.leave` | Leave a conversation |
| `chat.conversations.members` | `acceptInvitation` | `POST /im/v3/api/chat/conversations/{conversationId}/members/accept_invitation` | api-key-or-dual-token | `chat.conversations.members.acceptInvitation` | Accept a conversation invitation |
| `chat.conversations.preferences` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/preferences` | api-key-or-dual-token | `chat.conversations.preferences.retrieve` | Retrieve conversation preferences |
| `chat.conversations.preferences` | `update` | `PATCH /im/v3/api/chat/conversations/{conversationId}/preferences` | api-key-or-dual-token | `chat.conversations.preferences.update` | Update conversation preferences |
| `chat.conversations.profile` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/profile` | api-key-or-dual-token | `chat.conversations.profile.retrieve` | Retrieve conversation profile |
| `chat.conversations.profile` | `update` | `PATCH /im/v3/api/chat/conversations/{conversationId}/profile` | api-key-or-dual-token | `chat.conversations.profile.update` | Update conversation profile |
| `chat.conversations.readCursor` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/read_cursor` | api-key-or-dual-token | `chat.conversations.readCursor.retrieve` | Retrieve read cursor |
| `chat.conversations.readCursor` | `update` | `PATCH /im/v3/api/chat/conversations/{conversationId}/read_cursor` | api-key-or-dual-token | `chat.conversations.readCursor.update` | Update read cursor |
| `chat.conversations.typing` | `list` | `GET /im/v3/api/chat/conversations/{conversationId}/typing` | api-key-or-dual-token | `chat.conversations.typing.list` | List live typing indicators |
| `chat.conversations.typing` | `signal` | `POST /im/v3/api/chat/conversations/{conversationId}/typing/signal` | api-key-or-dual-token | `chat.conversations.typing.signal` | Signal typing in a conversation |
| `chat.conversations.memberDirectory` | `list` | `GET /im/v3/api/chat/conversations/{conversationId}/member_directory` | api-key-or-dual-token | `chat.conversations.memberDirectory.list` | List member directory |
| `chat.conversations.messages` | `list` | `GET /im/v3/api/chat/conversations/{conversationId}/messages` | api-key-or-dual-token | `chat.conversations.messages.list` | List conversation message history |
| `chat.conversations.messages` | `create` | `POST /im/v3/api/chat/conversations/{conversationId}/messages` | api-key-or-dual-token | `chat.conversations.messages.create` | Post a conversation message |
| `chat.conversations.systemChannel` | `publish` | `POST /im/v3/api/chat/conversations/{conversationId}/system_channel/publish` | api-key-or-dual-token | `chat.conversations.systemChannel.publish` | Publish a system channel message |
| `chat.conversations.pins` | `list` | `GET /im/v3/api/chat/conversations/{conversationId}/pins` | api-key-or-dual-token | `chat.conversations.pins.list` | List pinned messages |
| `chat.conversations.messages.interactionSummary` | `retrieve` | `GET /im/v3/api/chat/conversations/{conversationId}/messages/{messageId}/interaction_summary` | api-key-or-dual-token | `chat.conversations.messages.interactionSummary.retrieve` | Retrieve message interaction summary |
| `chat.messages.search` | `list` | `GET /im/v3/api/chat/messages/search` | api-key-or-dual-token | `chat.messages.search.list` | Search conversation message history |
| `chat.messages` | `edit` | `POST /im/v3/api/chat/messages/{messageId}/edit` | api-key-or-dual-token | `chat.messages.edit` | Edit a message |
| `chat.messages` | `recall` | `POST /im/v3/api/chat/messages/{messageId}/recall` | api-key-or-dual-token | `chat.messages.recall` | Recall a message |
| `chat.messages.favorites` | `list` | `GET /im/v3/api/chat/messages/favorites` | api-key-or-dual-token | `chat.messages.favorites.list` | List message favorites |
| `chat.messages.favorites` | `create` | `POST /im/v3/api/chat/messages/{messageId}/favorites` | api-key-or-dual-token | `chat.messages.favorites.create` | Favorite a message |
| `chat.messages.favorites` | `delete` | `DELETE /im/v3/api/chat/messages/favorites/{favoriteId}` | api-key-or-dual-token | `chat.messages.favorites.delete` | Delete a message favorite |
| `chat.messages.visibility` | `delete` | `DELETE /im/v3/api/chat/messages/{messageId}/visibility` | api-key-or-dual-token | `chat.messages.visibility.delete` | Delete message visibility for the current principal |
| `chat.messages.reactions` | `create` | `POST /im/v3/api/chat/messages/{messageId}/reactions` | api-key-or-dual-token | `chat.messages.reactions.create` | Add a message reaction |
| `chat.messages.reactions` | `remove` | `POST /im/v3/api/chat/messages/{messageId}/reactions/remove` | api-key-or-dual-token | `chat.messages.reactions.remove` | Remove a message reaction |
| `chat.messages` | `pin` | `POST /im/v3/api/chat/messages/{messageId}/pin` | api-key-or-dual-token | `chat.messages.pin` | Pin a message |
| `chat.messages` | `unpin` | `POST /im/v3/api/chat/messages/{messageId}/unpin` | api-key-or-dual-token | `chat.messages.unpin` | Unpin a message |
| `chat.rooms` | `list` | `GET /im/v3/api/chat/rooms` | api-key-or-dual-token | `chat.rooms.list` | List active rooms for the caller tenant and organization |
| `chat.rooms` | `create` | `POST /im/v3/api/chat/rooms` | api-key-or-dual-token | `chat.rooms.create` | Create a live, chat, or game room bound to a group conversation |
| `chat.rooms` | `retrieve` | `GET /im/v3/api/chat/rooms/{roomId}` | api-key-or-dual-token | `chat.rooms.retrieve` | Retrieve room metadata and active member count |
| `chat.rooms` | `update` | `PATCH /im/v3/api/chat/rooms/{roomId}` | api-key-or-dual-token | `chat.rooms.update` | Update mutable room capacity policy for an owner or administrator |
| `chat.rooms` | `enter` | `POST /im/v3/api/chat/rooms/{roomId}/enter` | api-key-or-dual-token | `chat.rooms.enter` | Enter a room as the authenticated principal |
| `chat.rooms` | `leave` | `POST /im/v3/api/chat/rooms/{roomId}/leave` | api-key-or-dual-token | `chat.rooms.leave` | Leave a room as the authenticated principal |
| `chat.rooms` | `dissolve` | `POST /im/v3/api/chat/rooms/{roomId}/dissolve` | api-key-or-dual-token | `chat.rooms.dissolve` | Dissolve a room as its owner and archive the bound conversation |
| `chat.rooms.messages` | `list` | `GET /im/v3/api/chat/rooms/{roomId}/messages` | api-key-or-dual-token | `chat.rooms.messages.list` | List room message history |
| `chat.rooms.messages` | `create` | `POST /im/v3/api/chat/rooms/{roomId}/messages` | api-key-or-dual-token | `chat.rooms.messages.create` | Post a room message |
| `spaces` | `list` | `GET /im/v3/api/spaces` | api-key-or-dual-token | `spaces.list` | List spaces |
| `spaces` | `create` | `POST /im/v3/api/spaces` | api-key-or-dual-token | `spaces.create` | Create a space |
| `spaces` | `retrieve` | `GET /im/v3/api/spaces/{spaceId}` | api-key-or-dual-token | `spaces.retrieve` | Retrieve a space |
| `spaces` | `update` | `PATCH /im/v3/api/spaces/{spaceId}` | api-key-or-dual-token | `spaces.update` | Update a space |
| `spaces` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}` | api-key-or-dual-token | `spaces.delete` | Delete a space |
| `spaces.members` | `list` | `GET /im/v3/api/spaces/{spaceId}/members` | api-key-or-dual-token | `spaces.members.list` | List spaces members |
| `spaces.members` | `create` | `POST /im/v3/api/spaces/{spaceId}/members` | api-key-or-dual-token | `spaces.members.create` | Create spaces members |
| `spaces.members` | `retrieve` | `GET /im/v3/api/spaces/{spaceId}/members/{userId}` | api-key-or-dual-token | `spaces.members.retrieve` | retrieve spaces members |
| `spaces.members` | `update` | `PATCH /im/v3/api/spaces/{spaceId}/members/{userId}` | api-key-or-dual-token | `spaces.members.update` | Update spaces members |
| `spaces.members` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}/members/{userId}` | api-key-or-dual-token | `spaces.members.delete` | Delete spaces members |
| `spaces.groups` | `list` | `GET /im/v3/api/spaces/{spaceId}/groups` | api-key-or-dual-token | `spaces.groups.list` | List spaces groups |
| `spaces.groups` | `create` | `POST /im/v3/api/spaces/{spaceId}/groups` | api-key-or-dual-token | `spaces.groups.create` | Create spaces groups |
| `spaces.groups` | `retrieve` | `GET /im/v3/api/spaces/{spaceId}/groups/{groupId}` | api-key-or-dual-token | `spaces.groups.retrieve` | retrieve spaces groups |
| `spaces.groups` | `update` | `PATCH /im/v3/api/spaces/{spaceId}/groups/{groupId}` | api-key-or-dual-token | `spaces.groups.update` | Update spaces groups |
| `spaces.groups` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}/groups/{groupId}` | api-key-or-dual-token | `spaces.groups.delete` | Delete spaces groups |
| `spaces.groups` | `transferOwner` | `POST /im/v3/api/spaces/{spaceId}/groups/{groupId}/transfer_owner` | api-key-or-dual-token | `spaces.groups.transferOwner` | Transfer spaces groups owner |
| `spaces.groups.members` | `list` | `GET /im/v3/api/spaces/{spaceId}/groups/{groupId}/members` | api-key-or-dual-token | `spaces.groups.members.list` | List spaces groups members |
| `spaces.groups.members` | `create` | `POST /im/v3/api/spaces/{spaceId}/groups/{groupId}/members` | api-key-or-dual-token | `spaces.groups.members.create` | Create spaces groups members |
| `spaces.groups.members` | `retrieve` | `GET /im/v3/api/spaces/{spaceId}/groups/{groupId}/members/{userId}` | api-key-or-dual-token | `spaces.groups.members.retrieve` | retrieve spaces groups members |
| `spaces.groups.members` | `update` | `PATCH /im/v3/api/spaces/{spaceId}/groups/{groupId}/members/{userId}` | api-key-or-dual-token | `spaces.groups.members.update` | Update spaces groups members |
| `spaces.groups.members` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}/groups/{groupId}/members/{userId}` | api-key-or-dual-token | `spaces.groups.members.delete` | Delete spaces groups members |
| `spaces.channels` | `list` | `GET /im/v3/api/spaces/{spaceId}/channels` | api-key-or-dual-token | `spaces.channels.list` | List spaces channels |
| `spaces.channels` | `create` | `POST /im/v3/api/spaces/{spaceId}/channels` | api-key-or-dual-token | `spaces.channels.create` | Create spaces channels |
| `spaces.channels` | `retrieve` | `GET /im/v3/api/spaces/{spaceId}/channels/{channelId}` | api-key-or-dual-token | `spaces.channels.retrieve` | retrieve spaces channels |
| `spaces.channels` | `update` | `PATCH /im/v3/api/spaces/{spaceId}/channels/{channelId}` | api-key-or-dual-token | `spaces.channels.update` | Update spaces channels |
| `spaces.channels` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}/channels/{channelId}` | api-key-or-dual-token | `spaces.channels.delete` | Delete spaces channels |
| `spaces.channels.accessRules` | `list` | `GET /im/v3/api/spaces/{spaceId}/channels/{channelId}/access_rules` | api-key-or-dual-token | `spaces.channels.accessRules.list` | List spaces channels access Rules |
| `spaces.channels.accessRules` | `create` | `POST /im/v3/api/spaces/{spaceId}/channels/{channelId}/access_rules` | api-key-or-dual-token | `spaces.channels.accessRules.create` | Create spaces channels access Rules |
| `spaces.channels.accessRules` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}/channels/{channelId}/access_rules/{ruleId}` | api-key-or-dual-token | `spaces.channels.accessRules.delete` | Delete spaces channels access Rules |
| `spaces.invites` | `list` | `GET /im/v3/api/spaces/{spaceId}/invites` | api-key-or-dual-token | `spaces.invites.list` | List spaces invites |
| `spaces.invites` | `create` | `POST /im/v3/api/spaces/{spaceId}/invites` | api-key-or-dual-token | `spaces.invites.create` | Create spaces invites |
| `spaces.invites` | `retrieve` | `GET /im/v3/api/spaces/{spaceId}/invites/{inviteCode}` | api-key-or-dual-token | `spaces.invites.retrieve` | retrieve spaces invites |
| `spaces.invites` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}/invites/{inviteCode}` | api-key-or-dual-token | `spaces.invites.delete` | Delete spaces invites |
| `spaces.invites` | `accept` | `POST /im/v3/api/spaces/{spaceId}/invites/{inviteCode}/accept` | api-key-or-dual-token | `spaces.invites.accept` | Accept spaces invites |
| `spaces.bans` | `list` | `GET /im/v3/api/spaces/{spaceId}/bans` | api-key-or-dual-token | `spaces.bans.list` | List spaces bans |
| `spaces.bans` | `create` | `POST /im/v3/api/spaces/{spaceId}/bans` | api-key-or-dual-token | `spaces.bans.create` | Create spaces bans |
| `spaces.bans` | `retrieve` | `GET /im/v3/api/spaces/{spaceId}/bans/{userId}` | api-key-or-dual-token | `spaces.bans.retrieve` | retrieve spaces bans |
| `spaces.bans` | `delete` | `DELETE /im/v3/api/spaces/{spaceId}/bans/{userId}` | api-key-or-dual-token | `spaces.bans.delete` | Delete spaces bans |
| `cloud.cloudUsers` | `list` | `GET /im/v3/api/cloud/users` | api-key-or-dual-token | `cloud.cloudUsers.list` | List application users |
| `cloud.cloudUsers` | `create` | `POST /im/v3/api/cloud/users` | api-key-or-dual-token | `cloud.cloudUsers.create` | Create an application user |
| `cloud.cloudUsers` | `retrieve` | `GET /im/v3/api/cloud/users/{userId}` | api-key-or-dual-token | `cloud.cloudUsers.retrieve` | Retrieve an application user |
| `cloud.cloudUsers` | `update` | `PATCH /im/v3/api/cloud/users/{userId}` | api-key-or-dual-token | `cloud.cloudUsers.update` | Update an application user |
| `cloud.cloudUsers.tokens` | `create` | `POST /im/v3/api/cloud/users/{userId}/tokens` | api-key-or-dual-token | `cloud.cloudUsers.tokens.create` | Issue an application user login token |
| `cloud.cloudConversations` | `retrieve` | `GET /im/v3/api/cloud/conversations/{conversationId}` | api-key-or-dual-token | `cloud.cloudConversations.retrieve` | Retrieve an application conversation |
| `cloud.cloudMessages` | `list` | `GET /im/v3/api/cloud/conversations/{conversationId}/messages` | api-key-or-dual-token | `cloud.cloudMessages.list` | List application conversation messages |
| `cloud.cloudMessages` | `create` | `POST /im/v3/api/cloud/conversations/{conversationId}/messages` | api-key-or-dual-token | `cloud.cloudMessages.create` | Send a message as the application or an application user |
| `cloud.cloudGroups` | `create` | `POST /im/v3/api/cloud/conversations/groups` | api-key-or-dual-token | `cloud.cloudGroups.create` | Create an application group conversation |
| `cloud.cloudUsage` | `retrieve` | `GET /im/v3/api/cloud/usage` | api-key-or-dual-token | `cloud.cloudUsage.retrieve` | Retrieve application usage for a calendar month |
| `cloud.cloudClient.me` | `retrieve` | `GET /im/v3/api/cloud/client/me` | api-key-or-dual-token | `cloud.cloudClient.me.retrieve` | Retrieve the current application user |
| `cloud.cloudClient.directConversations` | `create` | `POST /im/v3/api/cloud/client/conversations/direct` | api-key-or-dual-token | `cloud.cloudClient.directConversations.create` | Create or reuse a direct conversation |
| `cloud.cloudClient.groupConversations` | `create` | `POST /im/v3/api/cloud/client/conversations/groups` | api-key-or-dual-token | `cloud.cloudClient.groupConversations.create` | Create a group conversation |
| `cloud.cloudClient.conversations` | `list` | `GET /im/v3/api/cloud/client/conversations` | api-key-or-dual-token | `cloud.cloudClient.conversations.list` | List the current user inbox |
| `cloud.cloudClient.conversations` | `retrieve` | `GET /im/v3/api/cloud/client/conversations/{conversationId}` | api-key-or-dual-token | `cloud.cloudClient.conversations.retrieve` | Retrieve a conversation |
| `cloud.cloudClient.conversations` | `update` | `PATCH /im/v3/api/cloud/client/conversations/{conversationId}` | api-key-or-dual-token | `cloud.cloudClient.conversations.update` | Update group conversation metadata |
| `cloud.cloudClient.messages` | `list` | `GET /im/v3/api/cloud/client/conversations/{conversationId}/messages` | api-key-or-dual-token | `cloud.cloudClient.messages.list` | List conversation history |
| `cloud.cloudClient.messages` | `create` | `POST /im/v3/api/cloud/client/conversations/{conversationId}/messages` | api-key-or-dual-token | `cloud.cloudClient.messages.create` | Send a message as the current user |
| `cloud.cloudClient.messages` | `update` | `PATCH /im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}` | api-key-or-dual-token | `cloud.cloudClient.messages.update` | Edit a message sent by the current user |
| `cloud.cloudClient.messages` | `recall` | `POST /im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}/recall` | api-key-or-dual-token | `cloud.cloudClient.messages.recall` | Recall a message |
| `cloud.cloudClient.conversations` | `read` | `POST /im/v3/api/cloud/client/conversations/{conversationId}/read` | api-key-or-dual-token | `cloud.cloudClient.conversations.read` | Mark a conversation read through a sequence |
| `cloud.cloudClient.members` | `list` | `GET /im/v3/api/cloud/client/conversations/{conversationId}/members` | api-key-or-dual-token | `cloud.cloudClient.members.list` | List conversation members |
| `cloud.cloudClient.members` | `create` | `POST /im/v3/api/cloud/client/conversations/{conversationId}/members` | api-key-or-dual-token | `cloud.cloudClient.members.create` | Add group conversation members |
| `cloud.cloudClient.members` | `update` | `PATCH /im/v3/api/cloud/client/conversations/{conversationId}/members/{userId}` | api-key-or-dual-token | `cloud.cloudClient.members.update` | Update a conversation member |
| `cloud.cloudClient.members` | `delete` | `DELETE /im/v3/api/cloud/client/conversations/{conversationId}/members/{userId}` | api-key-or-dual-token | `cloud.cloudClient.members.delete` | Remove a group conversation member |
| `cloud.cloudClient.conversations` | `leave` | `POST /im/v3/api/cloud/client/conversations/{conversationId}/leave` | api-key-or-dual-token | `cloud.cloudClient.conversations.leave` | Leave a conversation |
| `cloud.cloudClient.conversations` | `dissolve` | `POST /im/v3/api/cloud/client/conversations/{conversationId}/dissolve` | api-key-or-dual-token | `cloud.cloudClient.conversations.dissolve` | Dissolve a group conversation |
| `cloud.cloudClient.conversations` | `transfer` | `POST /im/v3/api/cloud/client/conversations/{conversationId}/transfer` | api-key-or-dual-token | `cloud.cloudClient.conversations.transfer` | Transfer group ownership |
| `cloud.cloudClient.conversations.preferences` | `update` | `PUT /im/v3/api/cloud/client/conversations/{conversationId}/preferences` | api-key-or-dual-token | `cloud.cloudClient.conversations.preferences.update` | Update per-user conversation preferences |
| `cloud.cloudClient.sync` | `list` | `GET /im/v3/api/cloud/client/sync` | api-key-or-dual-token | `cloud.cloudClient.sync.list` | List per-user sync events after a sequence |
| `cloud.cloudClient.meDevices` | `list` | `GET /im/v3/api/cloud/client/me/devices` | api-key-or-dual-token | `cloud.cloudClient.meDevices.list` | List the current user devices |
| `cloud.cloudClient.meDevices` | `delete` | `DELETE /im/v3/api/cloud/client/me/devices/{deviceId}` | api-key-or-dual-token | `cloud.cloudClient.meDevices.delete` | Revoke a user device and its sessions |
| `cloud.cloudClient.sessions` | `revoke` | `POST /im/v3/api/cloud/client/sessions/{sessionId}/revoke` | api-key-or-dual-token | `cloud.cloudClient.sessions.revoke` | Revoke a user session |
| `cloud.cloudClient` | `logout` | `POST /im/v3/api/cloud/client/logout` | api-key-or-dual-token | `cloud.cloudClient.logout` | Revoke the current user session |
| `cloud.cloudGameRooms` | `list` | `GET /im/v3/api/cloud/game_rooms` | api-key-or-dual-token | `cloud.cloudGameRooms.list` | List application game rooms |
| `cloud.cloudGameRooms` | `create` | `POST /im/v3/api/cloud/game_rooms` | api-key-or-dual-token | `cloud.cloudGameRooms.create` | Create an application game room |
| `cloud.cloudGameRooms` | `retrieve` | `GET /im/v3/api/cloud/game_rooms/{roomId}` | api-key-or-dual-token | `cloud.cloudGameRooms.retrieve` | Retrieve an application game room |
| `cloud.cloudGameRooms` | `update` | `PATCH /im/v3/api/cloud/game_rooms/{roomId}` | api-key-or-dual-token | `cloud.cloudGameRooms.update` | Update an application game room |
| `cloud.cloudGameRooms` | `delete` | `DELETE /im/v3/api/cloud/game_rooms/{roomId}` | api-key-or-dual-token | `cloud.cloudGameRooms.delete` | Dissolve an application game room |
| `cloud.cloudClient.gameRooms` | `list` | `GET /im/v3/api/cloud/client/game_rooms` | api-key-or-dual-token | `cloud.cloudClient.gameRooms.list` | List active application game rooms |
| `cloud.cloudClient.gameRooms` | `join` | `POST /im/v3/api/cloud/client/game_rooms/{roomId}/join` | api-key-or-dual-token | `cloud.cloudClient.gameRooms.join` | Join a game room |
| `cloud.cloudClient.gameRooms` | `leave` | `POST /im/v3/api/cloud/client/game_rooms/{roomId}/leave` | api-key-or-dual-token | `cloud.cloudClient.gameRooms.leave` | Leave a game room |
| `data.channels` | `list` | `GET /im/v3/api/data/channels` | api-key-or-dual-token | `data.channels.list` | List data channels visible to the caller with cursor pagination |
| `data.channels` | `create` | `POST /im/v3/api/data/channels` | api-key-or-dual-token | `data.channels.create` | Create a direct, group, or broadcast data channel |
| `data.channels` | `retrieve` | `GET /im/v3/api/data/channels/{channelId}` | api-key-or-dual-token | `data.channels.retrieve` | Retrieve one data channel visible to the caller |
| `data.channels` | `update` | `PATCH /im/v3/api/data/channels/{channelId}` | api-key-or-dual-token | `data.channels.update` | Update data channel policy for the channel owner |
| `data.channels` | `delete` | `DELETE /im/v3/api/data/channels/{channelId}` | api-key-or-dual-token | `data.channels.delete` | Delete a data channel owned by the caller |
| `data.channels.members` | `list` | `GET /im/v3/api/data/channels/{channelId}/members` | api-key-or-dual-token | `data.channels.members.list` | List members of a data channel |
| `data.channels.members` | `create` | `POST /im/v3/api/data/channels/{channelId}/members` | api-key-or-dual-token | `data.channels.members.create` | Add or join a data channel member |
| `data.channels.members` | `delete` | `DELETE /im/v3/api/data/channels/{channelId}/members/{principalId}` | api-key-or-dual-token | `data.channels.members.delete` | Remove a member from a data channel or leave it |
| `data.channels.messages` | `list` | `GET /im/v3/api/data/channels/{channelId}/messages` | api-key-or-dual-token | `data.channels.messages.list` | Pull retained data channel messages after a cursor |
| `data.channels.messages` | `create` | `POST /im/v3/api/data/channels/{channelId}/messages` | api-key-or-dual-token | `data.channels.messages.create` | Publish a data message to a channel |
| `data.channels` | `ack` | `POST /im/v3/api/data/channels/{channelId}/ack` | api-key-or-dual-token | `data.channels.ack` | Acknowledge delivered data channel messages through a sequence |
| `data.stats` | `retrieve` | `GET /im/v3/api/data/stats` | api-key-or-dual-token | `data.stats.retrieve` | Retrieve data transfer runtime statistics |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/im-sdk` | `npm install @sdkwork/im-sdk` | `sdkwork-im-sdk-typescript` | materialized |
| Python | `sdkwork-im-sdk` | `pip install sdkwork-im-sdk` | `sdkwork-im-sdk-python` | materialized |
| Go | `github.com/sdkwork/sdkwork-im-sdk` | `go get github.com/sdkwork/sdkwork-im-sdk` | `sdkwork-im-sdk-go` | materialized |
| Java | `com.sdkwork:sdkwork-im-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-im-sdk:LATEST` | `sdkwork-im-sdk-java` | materialized |
| Kotlin | `com.sdkwork:sdkwork-im-sdk` | `implementation("com.sdkwork:sdkwork-im-sdk:LATEST")` | `sdkwork-im-sdk-kotlin` | materialized |
| Rust | `sdkwork-im-sdk` | `cargo add sdkwork-im-sdk` | `sdkwork-im-sdk-rust` | materialized |
| C# | `Sdkwork.Im.Sdk.Generated` | `dotnet add package Sdkwork.Im.Sdk.Generated` | `sdkwork-im-sdk-csharp` | materialized |
| Swift | `ImSdkGenerated` | `# Add package dependency: ImSdkGenerated` | `sdkwork-im-sdk-swift` | materialized |
| Flutter | `sdkwork_im_sdk` | `flutter pub add sdkwork_im_sdk` | `sdkwork-im-sdk-flutter` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [im-sdk-integration/SKILL.md](skills/im-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-im-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-im-sdk-python/generated/server-openapi/README.md`, `sdkwork-im-sdk-go/generated/server-openapi/README.md`, `sdkwork-im-sdk-java/generated/server-openapi/README.md`, `sdkwork-im-sdk-kotlin/generated/server-openapi/README.md`, `sdkwork-im-sdk-rust/generated/server-openapi/README.md`, `sdkwork-im-sdk-csharp/generated/server-openapi/README.md`, `sdkwork-im-sdk-swift/generated/server-openapi/README.md`, `sdkwork-im-sdk-flutter/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-im-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
