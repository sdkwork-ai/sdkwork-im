# SDKWork IM HTTP API Inventory

Status: active
Owner: `im-platform`
Generated: yes
Generator: `docs/sites/scripts/generate-contract-inventories.mjs`
Specs: `API_SPEC.md`, `DOCUMENTATION_SPEC.md`

This inventory contains only HTTP APIs owned by this repository. Sibling platform and product
dependencies mounted by a gateway are intentionally excluded. Authored OpenAPI under `apis/` is
the contract authority; SDK-family OpenAPI under `sdks/` is a deterministic materialization.

## Surface Summary

| Surface | Prefix | Operations | Authored authority | SDK authority | SDK family |
| --- | --- | ---: | --- | --- | --- |
| Open API | `/im/v3/api` | 193 | `apis/open-api/im/sdkwork-im-im.openapi.yaml` | `sdks/sdkwork-im-sdk/openapi/sdkwork-im-im.openapi.yaml` | `sdkwork-im-sdk` |
| App API | `/app/v3/api` | 24 | `apis/app-api/communication/sdkwork-im-app-api.openapi.yaml` | `sdks/sdkwork-im-app-sdk/openapi/sdkwork-im-app-api.openapi.yaml` | `sdkwork-im-app-sdk` |
| Backend API | `/backend/v3/api` | 72 | `apis/backend-api/communication/sdkwork-im-backend-api.openapi.yaml` | `sdks/sdkwork-im-backend-sdk/openapi/sdkwork-im-backend-api.openapi.yaml` | `sdkwork-im-backend-sdk` |
| **Total** | - | **289** | - | - | - |

## Operation Inventory

Each row is extracted from the authored OpenAPI `paths` object. Method, path, and `operationId`
are public contract identifiers and must change at the OpenAPI source before this file is regenerated.

### Open API (193)

| Method | Path | operationId |
| --- | --- | --- |
| `POST` | `/im/v3/api/calls/sessions` | `calls.sessions.create` |
| `GET` | `/im/v3/api/calls/sessions/{rtcSessionId}` | `calls.sessions.retrieve` |
| `POST` | `/im/v3/api/calls/sessions/{rtcSessionId}/accept` | `calls.sessions.accept` |
| `POST` | `/im/v3/api/calls/sessions/{rtcSessionId}/credentials` | `calls.sessions.credentials.create` |
| `POST` | `/im/v3/api/calls/sessions/{rtcSessionId}/credentials/refresh` | `calls.sessions.credentials.refresh` |
| `POST` | `/im/v3/api/calls/sessions/{rtcSessionId}/end` | `calls.sessions.end` |
| `POST` | `/im/v3/api/calls/sessions/{rtcSessionId}/invite` | `calls.sessions.invite` |
| `POST` | `/im/v3/api/calls/sessions/{rtcSessionId}/reject` | `calls.sessions.reject` |
| `GET` | `/im/v3/api/calls/sessions/{rtcSessionId}/signals` | `calls.sessions.signals.list` |
| `POST` | `/im/v3/api/calls/sessions/{rtcSessionId}/signals` | `calls.sessions.signals.create` |
| `POST` | `/im/v3/api/chat/conversations` | `conversations.create` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}` | `conversations.retrieve` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/agent_handoff` | `conversations.agentHandoff.retrieve` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/agent_handoff/accept` | `conversations.agentHandoff.accept` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/agent_handoff/close` | `conversations.agentHandoff.close` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/agent_handoff/resolve` | `conversations.agentHandoff.resolve` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/agents` | `conversations.agents.retrieve` |
| `PUT` | `/im/v3/api/chat/conversations/{conversationId}/agents` | `conversations.agents.update` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/binding` | `conversations.binding.retrieve` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/member_directory` | `conversations.memberDirectory.list` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/members` | `conversations.members.list` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/members/accept_invitation` | `conversations.members.acceptInvitation` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/members/add` | `conversations.members.add` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/members/change_role` | `conversations.members.changeRole` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/members/current` | `conversations.members.current.retrieve` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/members/leave` | `conversations.members.leave` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/members/remove` | `conversations.members.remove` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/members/transfer_owner` | `conversations.members.transferOwner` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/messages` | `conversations.messages.list` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/messages` | `conversations.messages.create` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/messages/{messageId}/interaction_summary` | `conversations.messages.interactionSummary.retrieve` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/pins` | `conversations.pins.list` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/preferences` | `conversations.preferences.retrieve` |
| `PATCH` | `/im/v3/api/chat/conversations/{conversationId}/preferences` | `conversations.preferences.update` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/profile` | `conversations.profile.retrieve` |
| `PATCH` | `/im/v3/api/chat/conversations/{conversationId}/profile` | `conversations.profile.update` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/read_cursor` | `conversations.readCursor.retrieve` |
| `PATCH` | `/im/v3/api/chat/conversations/{conversationId}/read_cursor` | `conversations.readCursor.update` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/system_channel/publish` | `conversations.systemChannel.publish` |
| `GET` | `/im/v3/api/chat/conversations/{conversationId}/typing` | `conversations.typing.list` |
| `POST` | `/im/v3/api/chat/conversations/{conversationId}/typing/signal` | `conversations.typing.signal` |
| `POST` | `/im/v3/api/chat/conversations/agent_dialogs` | `conversations.agentDialogs.create` |
| `POST` | `/im/v3/api/chat/conversations/agent_handoffs` | `conversations.agentHandoffs.create` |
| `POST` | `/im/v3/api/chat/conversations/direct_chats/bindings` | `conversations.directChats.bindings.create` |
| `POST` | `/im/v3/api/chat/conversations/shared_channel_links/sync` | `conversations.sharedChannelLinks.sync` |
| `POST` | `/im/v3/api/chat/conversations/system_channels` | `conversations.systemChannels.create` |
| `POST` | `/im/v3/api/chat/conversations/threads` | `conversations.threads.create` |
| `GET` | `/im/v3/api/chat/inbox` | `inbox.list` |
| `POST` | `/im/v3/api/chat/me/welcome/ensure` | `chat.me.welcome.ensure` |
| `POST` | `/im/v3/api/chat/messages/{messageId}/edit` | `messages.edit` |
| `POST` | `/im/v3/api/chat/messages/{messageId}/favorites` | `messages.favorites.create` |
| `POST` | `/im/v3/api/chat/messages/{messageId}/pin` | `messages.pin` |
| `POST` | `/im/v3/api/chat/messages/{messageId}/reactions` | `messages.reactions.create` |
| `POST` | `/im/v3/api/chat/messages/{messageId}/reactions/remove` | `messages.reactions.remove` |
| `POST` | `/im/v3/api/chat/messages/{messageId}/recall` | `messages.recall` |
| `POST` | `/im/v3/api/chat/messages/{messageId}/unpin` | `messages.unpin` |
| `DELETE` | `/im/v3/api/chat/messages/{messageId}/visibility` | `messages.visibility.delete` |
| `GET` | `/im/v3/api/chat/messages/favorites` | `messages.favorites.list` |
| `DELETE` | `/im/v3/api/chat/messages/favorites/{favoriteId}` | `messages.favorites.delete` |
| `GET` | `/im/v3/api/chat/messages/search` | `messages.search.list` |
| `GET` | `/im/v3/api/chat/rooms` | `rooms.list` |
| `POST` | `/im/v3/api/chat/rooms` | `rooms.create` |
| `GET` | `/im/v3/api/chat/rooms/{roomId}` | `rooms.retrieve` |
| `PATCH` | `/im/v3/api/chat/rooms/{roomId}` | `rooms.update` |
| `POST` | `/im/v3/api/chat/rooms/{roomId}/dissolve` | `rooms.dissolve` |
| `POST` | `/im/v3/api/chat/rooms/{roomId}/enter` | `rooms.enter` |
| `POST` | `/im/v3/api/chat/rooms/{roomId}/leave` | `rooms.leave` |
| `GET` | `/im/v3/api/chat/rooms/{roomId}/messages` | `rooms.messages.list` |
| `POST` | `/im/v3/api/chat/rooms/{roomId}/messages` | `rooms.messages.create` |
| `GET` | `/im/v3/api/cloud/client/conversations` | `cloudClient.conversations.list` |
| `GET` | `/im/v3/api/cloud/client/conversations/{conversationId}` | `cloudClient.conversations.retrieve` |
| `PATCH` | `/im/v3/api/cloud/client/conversations/{conversationId}` | `cloudClient.conversations.update` |
| `POST` | `/im/v3/api/cloud/client/conversations/{conversationId}/dissolve` | `cloudClient.conversations.dissolve` |
| `POST` | `/im/v3/api/cloud/client/conversations/{conversationId}/leave` | `cloudClient.conversations.leave` |
| `GET` | `/im/v3/api/cloud/client/conversations/{conversationId}/members` | `cloudClient.members.list` |
| `POST` | `/im/v3/api/cloud/client/conversations/{conversationId}/members` | `cloudClient.members.create` |
| `PATCH` | `/im/v3/api/cloud/client/conversations/{conversationId}/members/{userId}` | `cloudClient.members.update` |
| `DELETE` | `/im/v3/api/cloud/client/conversations/{conversationId}/members/{userId}` | `cloudClient.members.delete` |
| `GET` | `/im/v3/api/cloud/client/conversations/{conversationId}/messages` | `cloudClient.messages.list` |
| `POST` | `/im/v3/api/cloud/client/conversations/{conversationId}/messages` | `cloudClient.messages.create` |
| `PATCH` | `/im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}` | `cloudClient.messages.update` |
| `POST` | `/im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}/recall` | `cloudClient.messages.recall` |
| `PUT` | `/im/v3/api/cloud/client/conversations/{conversationId}/preferences` | `cloudClient.conversations.preferences.update` |
| `POST` | `/im/v3/api/cloud/client/conversations/{conversationId}/read` | `cloudClient.conversations.read` |
| `POST` | `/im/v3/api/cloud/client/conversations/{conversationId}/transfer` | `cloudClient.conversations.transfer` |
| `POST` | `/im/v3/api/cloud/client/conversations/direct` | `cloudClient.directConversations.create` |
| `POST` | `/im/v3/api/cloud/client/conversations/groups` | `cloudClient.groupConversations.create` |
| `GET` | `/im/v3/api/cloud/client/game_rooms` | `cloudClient.gameRooms.list` |
| `POST` | `/im/v3/api/cloud/client/game_rooms/{roomId}/join` | `cloudClient.gameRooms.join` |
| `POST` | `/im/v3/api/cloud/client/game_rooms/{roomId}/leave` | `cloudClient.gameRooms.leave` |
| `POST` | `/im/v3/api/cloud/client/logout` | `cloudClient.logout` |
| `GET` | `/im/v3/api/cloud/client/me` | `cloudClient.me.retrieve` |
| `GET` | `/im/v3/api/cloud/client/me/devices` | `cloudClient.meDevices.list` |
| `DELETE` | `/im/v3/api/cloud/client/me/devices/{deviceId}` | `cloudClient.meDevices.delete` |
| `POST` | `/im/v3/api/cloud/client/sessions/{sessionId}/revoke` | `cloudClient.sessions.revoke` |
| `GET` | `/im/v3/api/cloud/client/sync` | `cloudClient.sync.list` |
| `GET` | `/im/v3/api/cloud/conversations/{conversationId}` | `cloudConversations.retrieve` |
| `GET` | `/im/v3/api/cloud/conversations/{conversationId}/messages` | `cloudMessages.list` |
| `POST` | `/im/v3/api/cloud/conversations/{conversationId}/messages` | `cloudMessages.create` |
| `POST` | `/im/v3/api/cloud/conversations/groups` | `cloudGroups.create` |
| `GET` | `/im/v3/api/cloud/game_rooms` | `cloudGameRooms.list` |
| `POST` | `/im/v3/api/cloud/game_rooms` | `cloudGameRooms.create` |
| `GET` | `/im/v3/api/cloud/game_rooms/{roomId}` | `cloudGameRooms.retrieve` |
| `PATCH` | `/im/v3/api/cloud/game_rooms/{roomId}` | `cloudGameRooms.update` |
| `DELETE` | `/im/v3/api/cloud/game_rooms/{roomId}` | `cloudGameRooms.delete` |
| `GET` | `/im/v3/api/cloud/usage` | `cloudUsage.retrieve` |
| `GET` | `/im/v3/api/cloud/users` | `cloudUsers.list` |
| `POST` | `/im/v3/api/cloud/users` | `cloudUsers.create` |
| `GET` | `/im/v3/api/cloud/users/{userId}` | `cloudUsers.retrieve` |
| `PATCH` | `/im/v3/api/cloud/users/{userId}` | `cloudUsers.update` |
| `POST` | `/im/v3/api/cloud/users/{userId}/tokens` | `cloudUsers.tokens.create` |
| `GET` | `/im/v3/api/data/channels` | `data.channels.list` |
| `POST` | `/im/v3/api/data/channels` | `data.channels.create` |
| `GET` | `/im/v3/api/data/channels/{channelId}` | `data.channels.retrieve` |
| `PATCH` | `/im/v3/api/data/channels/{channelId}` | `data.channels.update` |
| `DELETE` | `/im/v3/api/data/channels/{channelId}` | `data.channels.delete` |
| `POST` | `/im/v3/api/data/channels/{channelId}/ack` | `data.channels.ack` |
| `GET` | `/im/v3/api/data/channels/{channelId}/members` | `data.channels.members.list` |
| `POST` | `/im/v3/api/data/channels/{channelId}/members` | `data.channels.members.create` |
| `DELETE` | `/im/v3/api/data/channels/{channelId}/members/{principalId}` | `data.channels.members.delete` |
| `GET` | `/im/v3/api/data/channels/{channelId}/messages` | `data.channels.messages.list` |
| `POST` | `/im/v3/api/data/channels/{channelId}/messages` | `data.channels.messages.create` |
| `GET` | `/im/v3/api/data/stats` | `data.stats.retrieve` |
| `POST` | `/im/v3/api/presence/heartbeat` | `presence.heartbeat` |
| `GET` | `/im/v3/api/presence/me` | `presence.me.retrieve` |
| `GET` | `/im/v3/api/realtime/events` | `realtime.events.list` |
| `POST` | `/im/v3/api/realtime/events/ack` | `realtime.events.ack` |
| `POST` | `/im/v3/api/realtime/subscriptions/sync` | `realtime.subscriptions.sync` |
| `GET` | `/im/v3/api/realtime/ws` | `realtime.ws.retrieve` |
| `GET` | `/im/v3/api/social/contacts` | `social.contacts.list` |
| `GET` | `/im/v3/api/social/contacts/{targetUserId}/preferences` | `social.contacts.preferences.retrieve` |
| `PATCH` | `/im/v3/api/social/contacts/{targetUserId}/preferences` | `social.contacts.preferences.update` |
| `POST` | `/im/v3/api/social/contacts/{targetUserId}/recommendations` | `social.contacts.recommendations.create` |
| `GET` | `/im/v3/api/social/contacts/tags` | `social.contacts.tags.list` |
| `POST` | `/im/v3/api/social/contacts/tags` | `social.contacts.tags.create` |
| `PATCH` | `/im/v3/api/social/contacts/tags/{tagId}` | `social.contacts.tags.update` |
| `DELETE` | `/im/v3/api/social/contacts/tags/{tagId}` | `social.contacts.tags.delete` |
| `GET` | `/im/v3/api/social/direct_chats` | `social.directChats.list` |
| `GET` | `/im/v3/api/social/direct_chats/{directChatId}` | `social.directChats.retrieve` |
| `GET` | `/im/v3/api/social/friend_requests` | `social.friendRequests.list` |
| `POST` | `/im/v3/api/social/friend_requests` | `social.friendRequests.create` |
| `POST` | `/im/v3/api/social/friend_requests/{friendRequestId}/accept` | `social.friendRequests.accept` |
| `POST` | `/im/v3/api/social/friend_requests/{friendRequestId}/cancel` | `social.friendRequests.cancel` |
| `POST` | `/im/v3/api/social/friend_requests/{friendRequestId}/decline` | `social.friendRequests.decline` |
| `GET` | `/im/v3/api/social/friend_requests/pending/count` | `social.friendRequests.pending.count.retrieve` |
| `GET` | `/im/v3/api/social/friendships` | `social.friendships.list` |
| `POST` | `/im/v3/api/social/friendships/{friendshipId}/remove` | `social.friendships.remove` |
| `GET` | `/im/v3/api/social/user_blocks` | `social.userBlocks.list` |
| `POST` | `/im/v3/api/social/user_blocks` | `social.userBlocks.create` |
| `DELETE` | `/im/v3/api/social/user_blocks/{blockId}` | `social.userBlocks.delete` |
| `GET` | `/im/v3/api/social/users` | `social.users.list` |
| `GET` | `/im/v3/api/social/users/{userId}/profile` | `social.users.profile.retrieve` |
| `PATCH` | `/im/v3/api/social/users/{userId}/profile` | `social.users.profile.update` |
| `GET` | `/im/v3/api/social/users/{userId}/settings` | `social.users.settings.retrieve` |
| `PATCH` | `/im/v3/api/social/users/{userId}/settings` | `social.users.settings.update` |
| `GET` | `/im/v3/api/spaces` | `spaces.list` |
| `POST` | `/im/v3/api/spaces` | `spaces.create` |
| `GET` | `/im/v3/api/spaces/{spaceId}` | `spaces.retrieve` |
| `PATCH` | `/im/v3/api/spaces/{spaceId}` | `spaces.update` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}` | `spaces.delete` |
| `GET` | `/im/v3/api/spaces/{spaceId}/bans` | `spaces.bans.list` |
| `POST` | `/im/v3/api/spaces/{spaceId}/bans` | `spaces.bans.create` |
| `GET` | `/im/v3/api/spaces/{spaceId}/bans/{userId}` | `spaces.bans.retrieve` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}/bans/{userId}` | `spaces.bans.delete` |
| `GET` | `/im/v3/api/spaces/{spaceId}/channels` | `spaces.channels.list` |
| `POST` | `/im/v3/api/spaces/{spaceId}/channels` | `spaces.channels.create` |
| `GET` | `/im/v3/api/spaces/{spaceId}/channels/{channelId}` | `spaces.channels.retrieve` |
| `PATCH` | `/im/v3/api/spaces/{spaceId}/channels/{channelId}` | `spaces.channels.update` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}/channels/{channelId}` | `spaces.channels.delete` |
| `GET` | `/im/v3/api/spaces/{spaceId}/channels/{channelId}/access_rules` | `spaces.channels.accessRules.list` |
| `POST` | `/im/v3/api/spaces/{spaceId}/channels/{channelId}/access_rules` | `spaces.channels.accessRules.create` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}/channels/{channelId}/access_rules/{ruleId}` | `spaces.channels.accessRules.delete` |
| `GET` | `/im/v3/api/spaces/{spaceId}/groups` | `spaces.groups.list` |
| `POST` | `/im/v3/api/spaces/{spaceId}/groups` | `spaces.groups.create` |
| `GET` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}` | `spaces.groups.retrieve` |
| `PATCH` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}` | `spaces.groups.update` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}` | `spaces.groups.delete` |
| `GET` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}/members` | `spaces.groups.members.list` |
| `POST` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}/members` | `spaces.groups.members.create` |
| `GET` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}/members/{userId}` | `spaces.groups.members.retrieve` |
| `PATCH` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}/members/{userId}` | `spaces.groups.members.update` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}/members/{userId}` | `spaces.groups.members.delete` |
| `POST` | `/im/v3/api/spaces/{spaceId}/groups/{groupId}/transfer_owner` | `spaces.groups.transferOwner` |
| `GET` | `/im/v3/api/spaces/{spaceId}/invites` | `spaces.invites.list` |
| `POST` | `/im/v3/api/spaces/{spaceId}/invites` | `spaces.invites.create` |
| `GET` | `/im/v3/api/spaces/{spaceId}/invites/{inviteCode}` | `spaces.invites.retrieve` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}/invites/{inviteCode}` | `spaces.invites.delete` |
| `POST` | `/im/v3/api/spaces/{spaceId}/invites/{inviteCode}/accept` | `spaces.invites.accept` |
| `GET` | `/im/v3/api/spaces/{spaceId}/members` | `spaces.members.list` |
| `POST` | `/im/v3/api/spaces/{spaceId}/members` | `spaces.members.create` |
| `GET` | `/im/v3/api/spaces/{spaceId}/members/{userId}` | `spaces.members.retrieve` |
| `PATCH` | `/im/v3/api/spaces/{spaceId}/members/{userId}` | `spaces.members.update` |
| `DELETE` | `/im/v3/api/spaces/{spaceId}/members/{userId}` | `spaces.members.delete` |

### App API (24)

| Method | Path | operationId |
| --- | --- | --- |
| `POST` | `/app/v3/api/automation/agent_responses` | `agentResponses.create` |
| `POST` | `/app/v3/api/automation/agent_responses/{streamId}/complete` | `agentResponses.complete` |
| `POST` | `/app/v3/api/automation/agent_responses/{streamId}/frames` | `agentResponses.frames.create` |
| `POST` | `/app/v3/api/automation/agent_tool_calls` | `agentToolCalls.create` |
| `POST` | `/app/v3/api/automation/executions` | `executions.create` |
| `GET` | `/app/v3/api/automation/executions/{executionId}` | `executions.retrieve` |
| `POST` | `/app/v3/api/automation/executions/{executionId}/agent_tool_calls/{toolCallId}/complete` | `agentToolCalls.complete` |
| `POST` | `/app/v3/api/chat/conversations/{conversationId}/archive` | `conversations.archive` |
| `GET` | `/app/v3/api/chat/conversations/{conversationId}/knowledgebase` | `conversations.knowledgebase.retrieve` |
| `POST` | `/app/v3/api/chat/conversations/{conversationId}/knowledgebase` | `conversations.knowledgebase.create` |
| `POST` | `/app/v3/api/chat/conversations/{conversationId}/knowledgebase/launch` | `conversations.knowledgebase.launch` |
| `GET` | `/app/v3/api/media/provider_health` | `mediaHealth.retrieve` |
| `GET` | `/app/v3/api/notifications` | `notifications.list` |
| `GET` | `/app/v3/api/notifications/{notificationId}` | `notifications.retrieve` |
| `POST` | `/app/v3/api/notifications/requests` | `notifications.requests.create` |
| `GET` | `/app/v3/api/portal/access` | `access.retrieve` |
| `GET` | `/app/v3/api/portal/automation` | `automation.retrieve` |
| `GET` | `/app/v3/api/portal/conversations` | `conversationSnapshot.retrieve` |
| `GET` | `/app/v3/api/portal/dashboard` | `dashboard.retrieve` |
| `GET` | `/app/v3/api/portal/governance` | `governance.retrieve` |
| `GET` | `/app/v3/api/portal/home` | `home.retrieve` |
| `GET` | `/app/v3/api/portal/media` | `media.retrieve` |
| `GET` | `/app/v3/api/portal/realtime` | `realtime.retrieve` |
| `GET` | `/app/v3/api/portal/workspace` | `workspace.retrieve` |

### Backend API (72)

| Method | Path | operationId |
| --- | --- | --- |
| `GET` | `/backend/v3/api/admin/cloud/applications` | `cloudBackend.applications.list` |
| `POST` | `/backend/v3/api/admin/cloud/applications` | `cloudBackend.applications.create` |
| `GET` | `/backend/v3/api/admin/cloud/applications/{applicationId}` | `cloudBackend.applications.retrieve` |
| `PATCH` | `/backend/v3/api/admin/cloud/applications/{applicationId}` | `cloudBackend.applications.update` |
| `GET` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments` | `cloudBackend.environments.list` |
| `GET` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials` | `cloudBackend.credentials.list` |
| `POST` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials` | `cloudBackend.credentials.create` |
| `POST` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/revoke` | `cloudBackend.credentials.revoke` |
| `POST` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/rotate` | `cloudBackend.credentials.rotate` |
| `GET` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/usage` | `cloudBackend.usage.retrieve` |
| `GET` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users` | `cloudBackend.users.list` |
| `POST` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users` | `cloudBackend.users.create` |
| `GET` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users/{userId}` | `cloudBackend.users.retrieve` |
| `PATCH` | `/backend/v3/api/admin/cloud/applications/{applicationId}/environments/{environment}/users/{userId}` | `cloudBackend.users.update` |
| `GET` | `/backend/v3/api/audit/export` | `audit.export.retrieve` |
| `GET` | `/backend/v3/api/audit/records` | `audit.records.list` |
| `POST` | `/backend/v3/api/audit/records` | `audit.records.create` |
| `GET` | `/backend/v3/api/audit/verify` | `verify.retrieve` |
| `GET` | `/backend/v3/api/automation/governance` | `governance.retrieve` |
| `POST` | `/backend/v3/api/control/nodes/{nodeId}/activate` | `nodes.activate` |
| `POST` | `/backend/v3/api/control/nodes/{nodeId}/drain` | `nodes.drain` |
| `POST` | `/backend/v3/api/control/nodes/{nodeId}/routes/migrate` | `nodes.routes.migrate` |
| `GET` | `/backend/v3/api/control/protocol_governance` | `protocolGovernance.retrieve` |
| `GET` | `/backend/v3/api/control/protocol_registry` | `protocolRegistry.retrieve` |
| `GET` | `/backend/v3/api/control/provider_bindings` | `control.providerBindings.list` |
| `POST` | `/backend/v3/api/control/provider_bindings` | `control.providerBindings.create` |
| `GET` | `/backend/v3/api/control/provider_policies` | `providerPolicies.list` |
| `GET` | `/backend/v3/api/control/provider_policies/diff` | `providerPolicies.diff.list` |
| `POST` | `/backend/v3/api/control/provider_policies/preview` | `providerPolicies.preview` |
| `POST` | `/backend/v3/api/control/provider_policies/rollback` | `providerPolicies.rollback` |
| `GET` | `/backend/v3/api/control/provider_registry` | `providerRegistry.retrieve` |
| `GET` | `/backend/v3/api/control/social/direct_chats/{directChatId}` | `social.directChats.retrieve` |
| `POST` | `/backend/v3/api/control/social/direct_chats/bindings` | `social.directChats.bindings.create` |
| `POST` | `/backend/v3/api/control/social/external_connections` | `social.externalConnections.create` |
| `GET` | `/backend/v3/api/control/social/external_connections/{connectionId}` | `social.externalConnections.retrieve` |
| `POST` | `/backend/v3/api/control/social/external_member_links` | `social.externalMemberLinks.create` |
| `GET` | `/backend/v3/api/control/social/external_member_links/{linkId}` | `social.externalMemberLinks.retrieve` |
| `GET` | `/backend/v3/api/control/social/friend_requests` | `social.friendRequests.list` |
| `POST` | `/backend/v3/api/control/social/friend_requests` | `social.friendRequests.create` |
| `GET` | `/backend/v3/api/control/social/friend_requests/{requestId}` | `social.friendRequests.retrieve` |
| `POST` | `/backend/v3/api/control/social/friend_requests/{requestId}/accept` | `social.friendRequests.accept` |
| `POST` | `/backend/v3/api/control/social/friend_requests/{requestId}/cancel` | `social.friendRequests.cancel` |
| `POST` | `/backend/v3/api/control/social/friend_requests/{requestId}/decline` | `social.friendRequests.decline` |
| `POST` | `/backend/v3/api/control/social/friendships` | `social.friendships.create` |
| `GET` | `/backend/v3/api/control/social/friendships/{friendshipId}` | `social.friendships.retrieve` |
| `POST` | `/backend/v3/api/control/social/friendships/{friendshipId}/remove` | `social.friendships.remove` |
| `POST` | `/backend/v3/api/control/social/runtime/claim_pending_shared_channel_sync_targeted` | `social.runtime.claimPendingSharedChannelSyncTargeted.create` |
| `GET` | `/backend/v3/api/control/social/runtime/dead_letter_shared_channel_sync` | `social.runtime.deadLetterSharedChannelSync.list` |
| `GET` | `/backend/v3/api/control/social/runtime/delivered_shared_channel_sync` | `social.runtime.deliveredSharedChannelSync.list` |
| `GET` | `/backend/v3/api/control/social/runtime/delivery_state_shared_channel_sync` | `social.runtime.deliveryStateSharedChannelSync.list` |
| `GET` | `/backend/v3/api/control/social/runtime/pending_shared_channel_sync` | `social.runtime.pendingSharedChannelSync.list` |
| `POST` | `/backend/v3/api/control/social/runtime/reclaim_stale_pending_shared_channel_sync` | `social.runtime.reclaimStalePendingSharedChannelSync.create` |
| `POST` | `/backend/v3/api/control/social/runtime/release_pending_shared_channel_sync_targeted` | `social.runtime.releasePendingSharedChannelSyncTargeted.create` |
| `POST` | `/backend/v3/api/control/social/runtime/repair_derived_snapshot` | `social.runtime.repairDerivedSnapshot.create` |
| `POST` | `/backend/v3/api/control/social/runtime/repair_shared_channel_sync` | `social.runtime.repairSharedChannelSync.create` |
| `POST` | `/backend/v3/api/control/social/runtime/republish_pending_shared_channel_sync_targeted` | `social.runtime.republishPendingSharedChannelSyncTargeted.create` |
| `POST` | `/backend/v3/api/control/social/runtime/requeue_dead_letter_shared_channel_sync` | `social.runtime.requeueDeadLetterSharedChannelSync.create` |
| `POST` | `/backend/v3/api/control/social/runtime/requeue_dead_letter_shared_channel_sync_targeted` | `social.runtime.requeueDeadLetterSharedChannelSyncTargeted.create` |
| `POST` | `/backend/v3/api/control/social/runtime/takeover_pending_shared_channel_sync_targeted` | `social.runtime.takeoverPendingSharedChannelSyncTargeted.create` |
| `POST` | `/backend/v3/api/control/social/shared_channel_policies` | `social.sharedChannelPolicies.create` |
| `GET` | `/backend/v3/api/control/social/shared_channel_policies/{policyId}` | `social.sharedChannelPolicies.retrieve` |
| `POST` | `/backend/v3/api/control/social/user_blocks` | `social.userBlocks.create` |
| `GET` | `/backend/v3/api/control/social/user_blocks/{blockId}` | `social.userBlocks.retrieve` |
| `GET` | `/backend/v3/api/ops/cluster` | `cluster.retrieve` |
| `GET` | `/backend/v3/api/ops/diagnostics` | `diagnostics.retrieve` |
| `GET` | `/backend/v3/api/ops/health` | `health.retrieve` |
| `GET` | `/backend/v3/api/ops/lag` | `lag.retrieve` |
| `GET` | `/backend/v3/api/ops/provider_bindings` | `ops.providerBindings.list` |
| `GET` | `/backend/v3/api/ops/provider_bindings/drift` | `ops.providerBindings.drift.retrieve` |
| `GET` | `/backend/v3/api/ops/replay_status` | `replayStatus.retrieve` |
| `POST` | `/backend/v3/api/ops/retention/purge` | `retention.purge` |
| `GET` | `/backend/v3/api/ops/runtime_dir` | `runtimeDir.retrieve` |

## Regeneration And Verification

```bash
node docs/sites/scripts/generate-contract-inventories.mjs --write
node docs/sites/scripts/generate-contract-inventories.mjs --check
pnpm test:apis-authority-standard
```
