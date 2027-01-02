import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

function read(relativePath) {
  return fs.readFileSync(path.join(repoRoot, relativePath), 'utf8');
}

const roomDomain = read('crates/im-domain-core/src/room.rs');
const roomRuntime = read('services/sdkwork-comms-conversation-service/src/runtime/room.rs');
const policy = read('services/sdkwork-comms-conversation-service/src/runtime/policy.rs');
const dataTransferRuntime = read('crates/sdkwork-im-data-transfer/src/runtime.rs');
const dataTransferCluster = read('crates/sdkwork-im-data-transfer/src/cluster.rs');
const dataTransferPersistence = read('crates/sdkwork-im-data-transfer/src/persistence.rs');
const cloudServiceModel = read('services/im-cloud-service/src/model.rs');
const cloudServiceDb = read('services/im-cloud-service/src/db.rs');
const cloudServiceMessaging = read('services/im-cloud-service/src/messaging.rs');
const cloudPaths = read('crates/sdkwork-routes-im-cloud-open-api/src/paths.rs');
const cloudManifest = read('crates/sdkwork-routes-im-cloud-open-api/src/manifest.rs');
const cloudHandlers = read('crates/sdkwork-routes-im-cloud-open-api/src/handlers.rs');
const cloudCoreTest = read('services/im-cloud-service/tests/cloud_core_test.rs');
const authorityOpenapi = read('apis/open-api/im/sdkwork-im-im.openapi.yaml');
const sdkMirrorOpenapi = read('sdks/sdkwork-im-sdk/openapi/sdkwork-im-im.openapi.yaml');
const roomPaths = read('crates/sdkwork-routes-im-chat-open-api/src/paths.rs');
const roomManifest = read('crates/sdkwork-routes-im-chat-open-api/src/manifest.rs');
const roomFlowTest = read('services/sdkwork-comms-conversation-service/tests/room_flow_test.rs');
const dataTransferTest = read('crates/sdkwork-im-data-transfer/tests/data_transfer_runtime_test.rs');
const gameGuide = read('docs/guides/game-chat-solution.md');
const auditDoc = read('docs/engineering/reviews/REVIEW-2027-01-02-game-chat-capability-audit.md');
const messageDomain = read('crates/im-domain-core/src/message.rs');
const roomService = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/services/RoomService.ts',
);
const httpSmokeTest = read(
  'services/sdkwork-comms-conversation-service/tests/http_smoke_test.rs',
);
const moderationDomain = read('crates/im-domain-core/src/moderation.rs');
const conversationRuntimeSource = read(
  'services/sdkwork-comms-conversation-service/src/runtime.rs',
);
const pcGameChatRail = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/components/GameChatRail.tsx',
);
const h5GameChatRail = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/components/Chat/GameChatRail.tsx',
);
const flutterGameChatRail = read(
  'apps/sdkwork-im-flutter-mobile/packages/sdkwork_im_flutter_mobile_chat/lib/src/widgets/game_chat_rail.dart',
);
const pcChatIndex = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/index.ts',
);
const h5ChatIndex = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/index.ts',
);
const flutterChatBarrel = read(
  'apps/sdkwork-im-flutter-mobile/packages/sdkwork_im_flutter_mobile_chat/lib/sdkwork_im_flutter_mobile_chat.dart',
);
const pcMessageInput = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/components/MessageInput.tsx',
);
const pcChatWindow = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/components/ChatWindow.tsx',
);
const h5ChatInputArea = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/components/Chat/ChatInputArea.tsx',
);
const h5ChatDetail = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/pages/ChatDetail.tsx',
);
const flutterConversationPage = read(
  'apps/sdkwork-im-flutter-mobile/packages/sdkwork_im_flutter_mobile_chat/lib/src/pages/chat_conversation_page.dart',
);
const pcGameMessage = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/services/GameMessage.ts',
);
const pcMessageItems = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/components/MessageItems.tsx',
);
const pcMessageList = read(
  'apps/sdkwork-im-pc/packages/sdkwork-im-pc-chat/src/components/MessageList.tsx',
);
const h5GameMessage = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/services/GameMessage.ts',
);
const h5GameMessageItem = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/components/MessageItem/GameMessage.tsx',
);
const h5ChatService = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/services/ChatService.ts',
);
const h5MessageItem = read(
  'apps/sdkwork-im-h5/packages/sdkwork-im-h5-chat/src/components/MessageItem/index.tsx',
);
const flutterGameMessage = read(
  'apps/sdkwork-im-flutter-mobile/packages/sdkwork_im_flutter_mobile_chat/lib/src/services/game_message_utils.dart',
);
const tsSdkRoomsModule = read(
  'sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/src/rooms-module.ts',
);
const tsSdkCloudModule = read(
  'sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/src/cloud-module.ts',
);
const flutterComposedGameHelpers = read(
  'sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/composed/im_sdk_composed/lib/src/game_chat_helpers.dart',
);
const tsSdkRoomsTest = read(
  'sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/tests/rooms.test.mjs',
);
const tsSdkCloudTest = read(
  'sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/tests/cloud-module.test.mjs',
);

assert.match(roomDomain, /SDKWORK_IM_GAME_QUICK_CHAT_SCHEMA/);
assert.match(roomDomain, /SDKWORK_IM_GAME_EMOTE_SCHEMA/);
assert.match(roomDomain, /SDKWORK_IM_GAME_SYSTEM_NOTICE_SCHEMA/);
assert.match(roomDomain, /game_move_schema_ref/);

for (const [label, source] of [
  ['authority openapi', authorityOpenapi],
  ['sdk openapi mirror', sdkMirrorOpenapi],
]) {
  const createRoomMatch = source.match(/CreateRoomRequest:\n([\s\S]*?)(?:\n    RoomView:)/u);
  assert.ok(createRoomMatch, `${label} must declare CreateRoomRequest before RoomView`);
  const schema = createRoomMatch[1];
  assert.doesNotMatch(
    schema,
    /required:\s*\n(?:\s*-\s+\w+\s*\n)*\s*-\s+conversationId/u,
    `${label} CreateRoomRequest.conversationId must be optional`,
  );
  assert.match(schema, /maxMembers:/u, `${label} must declare room maxMembers`);
  assert.match(schema, /minimum:\s*2/u, `${label} room maxMembers minimum`);
  assert.match(schema, /maximum:\s*10000/u, `${label} room maxMembers maximum`);
  assert.match(source, /\/im\/v3\/api\/chat\/rooms\/\{roomId\}\/messages:/u);
  assert.match(source, /operationId: rooms\.messages\.list/u);
  assert.match(source, /operationId: rooms\.messages\.create/u);
  assert.match(source, /operationId: rooms\.list/u);
  assert.match(source, /operationId: rooms\.update/u);
  assert.match(source, /operationId: rooms\.dissolve/u);
  assert.match(source, /operationId: cloudGameRooms\.list/u);
  assert.match(source, /operationId: cloudGameRooms\.create/u);
  assert.match(source, /operationId: cloudGameRooms\.delete/u);
  assert.match(source, /operationId: cloudClient\.gameRooms\.join/u);
  assert.match(source, /CloudGameRoom:/u);
}

assert.match(roomPaths, /pub const ROOM_MESSAGES/);
assert.match(roomPaths, /pub const ROOM_DISSOLVE/);
assert.match(roomManifest, /rooms\.list/);
assert.match(roomManifest, /rooms\.update/);
assert.match(roomManifest, /rooms\.dissolve/);
assert.match(roomManifest, /rooms\.messages\.list/);
assert.match(roomManifest, /rooms\.messages\.create/);
assert.match(roomRuntime, /resolve_room_conversation_id_from_auth_context/);
assert.match(roomRuntime, /list_rooms_from_auth_context/);
assert.match(roomRuntime, /update_room_from_auth_context/);
assert.match(roomRuntime, /dissolve_room_from_auth_context/);

assert.match(roomRuntime, /max_members:\s*Option<i32>/);
assert.match(roomRuntime, /room maxMembers must be between 2 and/);
assert.match(roomRuntime, /fn room_max_members/);
assert.match(policy, /policy\.max_members/);
assert.match(policy, /SDKWORK_IM_GAME_ROOM_MESSAGE_RATE_LIMIT/);
assert.match(policy, /SDKWORK_IM_CHAT_ROOM_MESSAGE_RATE_LIMIT/);
assert.match(policy, /SDKWORK_IM_ROOM_MESSAGE_RATE_LIMIT_MAX_BUCKETS/);
assert.match(policy, /struct RoomMessageRateLimiter/);
assert.match(policy, /retain\(/);
assert.match(policy, /room message rate limit exceeded/);
assert.match(roomFlowTest, /test_game_room_custom_capacity_is_enforced/);
assert.match(roomFlowTest, /test_game_room_message_rate_limit_rejects_burst_posts/);
assert.match(messageDomain, /SDKWORK_IM_GAME_QUICK_CHAT_SCHEMA =>/);
assert.match(messageDomain, /Quick chat: \{value\}/);
assert.match(messageDomain, /Emote: \{value\}/);
assert.match(messageDomain, /Notice: \{value\}/);
assert.match(roomService, /postGameQuickChat/);
assert.match(roomService, /postGameEmote/);
assert.match(roomService, /postGameSystemNotice/);
assert.match(httpSmokeTest, /test_game_room_capacity_and_quick_chat_over_http/);
assert.match(moderationDomain, /pub trait MessageModerationProvider/);
assert.match(moderationDomain, /pub trait ModerationAuditSink/);
assert.match(moderationDomain, /KeywordModerationProvider/);
assert.match(conversationRuntimeSource, /with_message_moderation/);
assert.match(conversationRuntimeSource, /moderation_audit_sink/);
assert.match(roomFlowTest, /test_game_room_moderation_blocks_content_and_records_audit_evidence/);
for (const [label, source] of [
  ['PC GameChatRail', pcGameChatRail],
  ['H5 GameChatRail', h5GameChatRail],
]) {
  assert.match(source, /export interface GameChatRailProps/u, `${label} props`);
  assert.match(source, /role="toolbar"/u, `${label} toolbar semantics`);
  assert.match(source, /onQuickPhrase/u, `${label} quick chat callback`);
  assert.match(source, /onEmote/u, `${label} emote callback`);
  assert.match(source, /aria-label=/u, `${label} accessible names`);
  assert.doesNotMatch(source, /fetch\(|XMLHttpRequest|axios/u, `${label} must not call raw HTTP`);
}
assert.match(pcChatIndex, /GameChatRail/);
assert.match(h5ChatIndex, /GameChatRail/);
assert.match(flutterGameChatRail, /class GameChatRail extends StatelessWidget/);
assert.match(flutterGameChatRail, /Semantics\(/);
assert.match(flutterGameChatRail, /onQuickPhrase/);
assert.match(flutterGameChatRail, /onEmote/);
assert.doesNotMatch(flutterGameChatRail, /http\.|Dio\(/);
assert.match(flutterChatBarrel, /game_chat_rail\.dart/);
assert.match(pcMessageInput, /gameChatRail\?: React\.ReactNode/);
assert.match(pcMessageInput, /\{gameChatRail &&/);
assert.match(pcChatWindow, /gameChatRail\?: React\.ReactNode/);
assert.match(pcChatWindow, /gameChatRail=\{gameChatRail\}/);
assert.match(h5ChatInputArea, /gameChatRail\?: React\.ReactNode/);
assert.match(h5ChatInputArea, /\{gameChatRail \?/);
assert.match(h5ChatDetail, /gameChatRail\?: ReactNode/);
assert.match(h5ChatDetail, /gameChatRail=\{gameChatRail\}/);
assert.match(flutterConversationPage, /final Widget\? gameChatRail;/);
assert.match(flutterConversationPage, /widget\.gameChatRail \?\? const SizedBox\.shrink\(\)/);
assert.match(pcGameMessage, /parseGameMessageParts/);
assert.match(pcGameMessage, /SDKWORK_IM_GAME_QUICK_CHAT_SCHEMA/);
assert.match(pcMessageItems, /export const GameMessageItem/);
assert.match(pcMessageItems, /data-game-message=\{descriptor\.kind\}/);
assert.match(pcMessageList, /parseGameMessageParts\(msg\.parts\)/);
assert.match(pcMessageList, /SystemMessageItem/);
assert.match(h5GameMessage, /parseGameMessageParts/);
assert.match(h5GameMessageItem, /readGameMessageDescriptor/);
assert.match(h5GameMessageItem, /data-game-message=\{descriptor\.kind\}/);
assert.match(h5ChatService, /parseGameMessageParts/);
assert.match(h5ChatService, /metadata = \{[\s\S]*gameMessage/);
assert.match(h5MessageItem, /<GameMessage msg=\{msg\} descriptor=\{gameMessage\} \/>/);
assert.match(flutterGameMessage, /resolveGameMessage/);
assert.match(flutterGameMessage, /gameQuickChatSchema/);
assert.match(flutterConversationPage, /_GameMessageBody/);
assert.match(flutterConversationPage, /resolveGameMessage\(entry\)/);
assert.match(tsSdkRoomsModule, /postGameQuickChat/);
assert.match(tsSdkRoomsModule, /postGameEmote/);
assert.match(tsSdkRoomsModule, /postGameSystemNotice/);
assert.match(tsSdkRoomsModule, /postGameMove/);
assert.match(tsSdkRoomsModule, /dissolve\(roomId: string\)/);
assert.match(tsSdkRoomsModule, /readonly messages: ImRoomMessagesModule/);
assert.match(tsSdkCloudModule, /createGameRoom/);
assert.match(tsSdkCloudModule, /listGameRooms/);
assert.match(tsSdkCloudModule, /dissolveGameRoom/);
assert.match(tsSdkCloudModule, /joinGameRoom/);
assert.match(tsSdkCloudModule, /leaveGameRoom/);
assert.match(flutterComposedGameHelpers, /createImGameQuickChatMessage/);
assert.match(flutterComposedGameHelpers, /createImGameEmoteMessage/);
assert.match(flutterComposedGameHelpers, /createImGameSystemNoticeMessage/);
assert.match(flutterComposedGameHelpers, /postGameQuickChat/);
assert.match(tsSdkRoomsTest, /builds game quick chat, emote, system notice, and move DataParts/);
assert.match(tsSdkCloudTest, /supports IM Cloud game room lifecycle for server keys and app users/);
for (const [language, callsFile] of [
  [
    'typescript',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/generated/server-openapi/src/api/calls.ts',
  ],
  [
    'python',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/generated/server-openapi/sdkwork_im_sdk_generated/api/calls.py',
  ],
  [
    'go',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-go/generated/server-openapi/api/calls.go',
  ],
  [
    'java',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/generated/server-openapi/src/main/java/com/sdkwork/im/sdk/generated/api/CallsApi.java',
  ],
  [
    'kotlin',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-kotlin/generated/server-openapi/src/main/kotlin/com/sdkwork/im/sdk/generated/api/CallsApi.kt',
  ],
  [
    'rust',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-rust/generated/server-openapi/src/api/calls.rs',
  ],
  [
    'csharp',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-csharp/generated/server-openapi/Api/CallsApi.cs',
  ],
  [
    'swift',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-swift/generated/server-openapi/Sources/API/CallsApi.swift',
  ],
  [
    'flutter',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/generated/server-openapi/lib/src/api/calls.dart',
  ],
]) {
  const callsSource = read(callsFile);
  assert.match(
    callsSource,
    /\/calls\/sessions/,
    `${language} generated SDK must include call session signaling operations`,
  );
  for (const segment of ['invite', 'accept', 'reject', 'end', 'signals', 'credentials']) {
    assert.match(
      callsSource,
      new RegExp(segment, 'u'),
      `${language} generated SDK must include call ${segment} operation`,
    );
  }
}

for (const [language, cloudFile, chatFile] of [
  [
    'typescript',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/generated/server-openapi/src/api/cloud.ts',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-typescript/generated/server-openapi/src/api/chat.ts',
  ],
  [
    'python',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/generated/server-openapi/sdkwork_im_sdk_generated/api/cloud.py',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-python/generated/server-openapi/sdkwork_im_sdk_generated/api/chat.py',
  ],
  [
    'go',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-go/generated/server-openapi/api/cloud.go',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-go/generated/server-openapi/api/chat.go',
  ],
  [
    'java',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/generated/server-openapi/src/main/java/com/sdkwork/im/sdk/generated/api/CloudApi.java',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-java/generated/server-openapi/src/main/java/com/sdkwork/im/sdk/generated/api/ChatApi.java',
  ],
  [
    'kotlin',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-kotlin/generated/server-openapi/src/main/kotlin/com/sdkwork/im/sdk/generated/api/CloudApi.kt',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-kotlin/generated/server-openapi/src/main/kotlin/com/sdkwork/im/sdk/generated/api/ChatApi.kt',
  ],
  [
    'rust',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-rust/generated/server-openapi/src/api/cloud.rs',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-rust/generated/server-openapi/src/api/chat.rs',
  ],
  [
    'csharp',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-csharp/generated/server-openapi/Api/CloudApi.cs',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-csharp/generated/server-openapi/Api/ChatApi.cs',
  ],
  [
    'swift',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-swift/generated/server-openapi/Sources/API/CloudApi.swift',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-swift/generated/server-openapi/Sources/API/ChatApi.swift',
  ],
  [
    'flutter',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/generated/server-openapi/lib/src/api/cloud.dart',
    'sdks/sdkwork-im-sdk/sdkwork-im-sdk-flutter/generated/server-openapi/lib/src/api/chat.dart',
  ],
]) {
  const cloudSource = read(cloudFile);
  const chatSource = read(chatFile);
  assert.match(
    cloudSource,
    /\/cloud\/game_rooms/,
    `${language} generated SDK must include cloud game room operations`,
  );
  assert.match(
    cloudSource,
    /\/cloud\/client\/game_rooms/,
    `${language} generated SDK must include client game room operations`,
  );
  assert.match(
    chatSource,
    /\/chat\/rooms/,
    `${language} generated SDK must include room management operations`,
  );
  assert.match(
    chatSource,
    /dissolve/,
    `${language} generated SDK must include room dissolve operation`,
  );
  assert.match(
    chatSource,
    /rooms.*messages|messages.*rooms/i,
    `${language} generated SDK must include room message operations`,
  );
}

assert.match(dataTransferRuntime, /subscribers:\s*HashMap<LinkKey, Weak<LinkQueueShared>>/);
assert.match(dataTransferRuntime, /state\.subscribers\.iter\(\)/);
assert.match(dataTransferRuntime, /fn enqueue_shared/);
assert.match(dataTransferRuntime, /dead_subscribers/);
assert.match(dataTransferRuntime, /caller\.tenant_id, caller\.organization_id, caller\.principal_id/);
const publishStart = dataTransferRuntime.indexOf('pub fn publish(');
const publishEnd = dataTransferRuntime.indexOf('pub fn pull_messages(', publishStart);
assert.ok(publishStart >= 0 && publishEnd > publishStart, 'publish function must exist');
const publishBody = dataTransferRuntime.slice(publishStart, publishEnd);
assert.doesNotMatch(
  publishBody,
  /self\.inner\.links\.iter\(\)/u,
  'data publish must use the subscriber index instead of scanning all links',
);
assert.match(dataTransferTest, /subscriber_index_fans_out_only_to_channel_subscribers_and_cleans_up_closed_links/);
assert.match(dataTransferCluster, /enum DataTransferClusterEvent/);
assert.match(dataTransferCluster, /trait DataTransferClusterTransport/);
assert.match(dataTransferPersistence, /trait DataTransferSnapshotStore/);
assert.match(dataTransferPersistence, /struct JsonFileSnapshotStore/);
assert.match(dataTransferRuntime, /pub fn apply_cluster_event/);
assert.match(dataTransferRuntime, /pub fn persist_snapshot/);
assert.match(dataTransferTest, /cluster_events_replicate_channel_members_messages_and_cursors_between_nodes/);
assert.match(dataTransferTest, /snapshot_store_restores_channels_messages_and_cursors_after_restart/);
assert.match(cloudServiceModel, /pub struct GameRoomView/);
assert.match(cloudServiceModel, /pub struct CreateGameRoomRequest/);
assert.match(cloudServiceMessaging, /pub fn create_game_room_sync/);
assert.match(cloudServiceMessaging, /pub fn list_game_rooms_sync/);
assert.match(cloudServiceMessaging, /pub fn update_game_room_sync/);
assert.match(cloudServiceMessaging, /pub fn dissolve_game_room_sync/);
assert.match(cloudServiceMessaging, /pub fn join_game_room_sync/);
assert.match(cloudServiceMessaging, /pub fn leave_game_room_sync/);
assert.match(cloudServiceMessaging, /GAME_ROOM_SETTINGS_KEY/);
assert.match(cloudPaths, /\/im\/v3\/api\/cloud\/game_rooms/);
assert.match(cloudManifest, /cloudGameRooms\.list/);
assert.match(cloudManifest, /cloudGameRooms\.create/);
assert.match(cloudManifest, /cloudGameRooms\.retrieve/);
assert.match(cloudManifest, /cloudGameRooms\.update/);
assert.match(cloudManifest, /cloudGameRooms\.delete/);
assert.match(cloudManifest, /cloudClient\.gameRooms\.join/);
assert.match(cloudManifest, /cloudClient\.gameRooms\.leave/);
assert.match(cloudHandlers, /async fn create_game_room/);
assert.match(cloudHandlers, /async fn join_game_room/);
assert.match(cloudCoreTest, /cloud_game_rooms_are_tenant_application_scoped_and_enforce_capacity/);
assert.match(cloudServiceDb, /pub\(crate\) fn moderate_message/);
assert.match(cloudServiceDb, /with_message_moderation/);
assert.match(cloudServiceDb, /with_moderation_audit_sink/);
assert.match(cloudServiceMessaging, /self\.moderate_message\(/);
assert.match(cloudServiceMessaging, /message blocked by moderation/);
assert.match(cloudCoreTest, /cloud_messages_are_moderated_and_audit_records_emitted/);

for (const section of [
  'Game Chat And In-Game Communication Solution',
  'Match chat',
  'Lobby',
  'World channel',
  'Quick chat',
  'Emote',
  'Moderation',
  'rate limit',
  'Reconnect',
  'High-Concurrency',
  'Voice chat',
]) {
  assert.match(gameGuide, new RegExp(section, 'iu'), `game guide must cover ${section}`);
}
assert.match(auditDoc, /Residual Gaps/);
assert.match(auditDoc, /CreateRoomRequest/);
assert.match(auditDoc, /per-channel weak/);

console.log('sdkwork-im-game-chat-solution-standard: ok');
