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
}

assert.match(roomPaths, /pub const ROOM_MESSAGES/);
assert.match(roomManifest, /rooms\.messages\.list/);
assert.match(roomManifest, /rooms\.messages\.create/);
assert.match(roomRuntime, /resolve_room_conversation_id_from_auth_context/);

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
]) {
  assert.match(gameGuide, new RegExp(section, 'iu'), `game guide must cover ${section}`);
}
assert.match(auditDoc, /Residual Gaps/);
assert.match(auditDoc, /CreateRoomRequest/);
assert.match(auditDoc, /per-channel weak/);

console.log('sdkwork-im-game-chat-solution-standard: ok');
