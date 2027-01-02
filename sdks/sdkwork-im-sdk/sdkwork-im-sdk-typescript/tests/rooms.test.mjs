import { describe, it } from 'node:test';
import assert from 'node:assert/strict';

import {
  IM_GAME_EMOTE_SCHEMA,
  IM_GAME_MOVE_SCHEMA_PREFIX,
  IM_GAME_QUICK_CHAT_SCHEMA,
  IM_GAME_SYSTEM_NOTICE_SCHEMA,
  ImRoomsModule,
} from '../dist/rooms-module.js';

function createPort() {
  const calls = [];
  const port = {
    chat: {
      rooms: {
        create: async (body) => {
          calls.push(['rooms.create', body]);
          return { conversationId: 'r_1', roomId: body.roomId };
        },
        list: async (params) => {
          calls.push(['rooms.list', params]);
          return { items: [{ roomId: 'r_1' }], pageInfo: { mode: 'cursor', hasMore: false } };
        },
        retrieve: async (roomId) => {
          calls.push(['rooms.retrieve', roomId]);
          return { roomId, members: [] };
        },
        update: async (roomId, body) => {
          calls.push(['rooms.update', roomId, body]);
          return { roomId, maxMembers: body.maxMembers };
        },
        dissolve: async (roomId) => {
          calls.push(['rooms.dissolve', roomId]);
          return { roomId, accepted: true, status: 'dissolved' };
        },
        enter: async (roomId) => {
          calls.push(['rooms.enter', roomId]);
          return { roomId, entered: true };
        },
        leave: async (roomId) => {
          calls.push(['rooms.leave', roomId]);
          return { roomId, left: true };
        },
        messages: {
          list: async (roomId, params) => {
            calls.push(['rooms.messages.list', roomId, params]);
            return { items: [], pageInfo: { mode: 'cursor', hasMore: false }, highWatermark: '0' };
          },
          create: async (roomId, body) => {
            calls.push(['rooms.messages.create', roomId, body]);
            return { messageId: 'm_1', messageSeq: '1' };
          },
        },
      },
    },
  };
  return { port, calls };
}

describe('IM SDK rooms game facade', () => {
  it('exposes room management and room message methods', async () => {
    const { port, calls } = createPort();
    const rooms = new ImRoomsModule(port);
    await rooms.create({ roomId: 'r_1', roomKind: 'game', maxMembers: 8 });
    await rooms.list({ pageSize: 20, cursor: 'c1' });
    await rooms.get('r_1');
    await rooms.update('r_1', { maxMembers: 4 });
    await rooms.dissolve('r_1');
    await rooms.enter('r_1');
    await rooms.leave('r_1');
    await rooms.messages.list('r_1', { pageSize: 30 });
    await rooms.messages.create('r_1', { text: 'hi', clientMsgId: 'c-1' });

    assert.deepEqual(calls.map((call) => call[0]), [
      'rooms.create',
      'rooms.list',
      'rooms.retrieve',
      'rooms.update',
      'rooms.dissolve',
      'rooms.enter',
      'rooms.leave',
      'rooms.messages.list',
      'rooms.messages.create',
    ]);
    assert.equal(calls[0][1].roomKind, 'game');
    assert.equal(calls[0][1].maxMembers, 8);
    assert.deepEqual(calls[2], ['rooms.retrieve', 'r_1']);
    assert.equal(calls[3][2].maxMembers, 4);
    assert.deepEqual(calls[4], ['rooms.dissolve', 'r_1']);
    assert.equal(calls[7][2].pageSize, 30);
    assert.equal(calls[8][2].clientMsgId, 'c-1');
  });

  it('builds game quick chat, emote, system notice, and move DataParts', async () => {
    const { port, calls } = createPort();
    const rooms = new ImRoomsModule(port);

    await rooms.postGameQuickChat('r_1', 'attack_mid', {
      locale: 'en-US',
      clientMsgId: 'q-1',
    });
    await rooms.postGameEmote('r_1', 'gg', { slot: 2 });
    await rooms.postGameSystemNotice('r_1', 'Match starting', {
      noticeId: 'match_start',
    });
    await rooms.postGameMove('r_1', {
      gameKey: 'chess',
      payload: { from: 'e2', to: 'e4' },
      clientMsgId: 'move-1',
    });

    const callsCreated = calls.filter((call) => call[0] === 'rooms.messages.create');
    assert.equal(callsCreated.length, 4);

    const quick = callsCreated[0][2];
    assert.equal(quick.summary, 'Quick chat: attack_mid');
    assert.equal(quick.clientMsgId, 'q-1');
    assert.equal(quick.parts[0].kind, 'data');
    assert.equal(quick.parts[0].schemaRef, IM_GAME_QUICK_CHAT_SCHEMA);
    assert.equal(quick.parts[0].encoding, 'application/json');
    assert.deepEqual(JSON.parse(quick.parts[0].payload), {
      phraseId: 'attack_mid',
      locale: 'en-US',
    });

    const emote = callsCreated[1][2];
    assert.equal(emote.summary, 'Emote: gg');
    assert.equal(emote.parts[0].schemaRef, IM_GAME_EMOTE_SCHEMA);
    assert.deepEqual(JSON.parse(emote.parts[0].payload), { emoteId: 'gg', slot: 2 });

    const notice = callsCreated[2][2];
    assert.equal(notice.summary, 'Notice: Match starting');
    assert.equal(notice.parts[0].schemaRef, IM_GAME_SYSTEM_NOTICE_SCHEMA);
    assert.deepEqual(JSON.parse(notice.parts[0].payload), {
      text: 'Match starting',
      noticeId: 'match_start',
    });

    const move = callsCreated[3][2];
    assert.equal(move.parts[0].schemaRef, `${IM_GAME_MOVE_SCHEMA_PREFIX}chess.move`);
    assert.deepEqual(JSON.parse(move.parts[0].payload), { from: 'e2', to: 'e4' });
  });

  it('rejects empty game identifiers before dispatch', () => {
    const { port, calls } = createPort();
    const rooms = new ImRoomsModule(port);
    assert.throws(() => rooms.postGameQuickChat('r_1', '  '), /phraseId/u);
    assert.throws(() => rooms.postGameEmote('r_1', ''), /emoteId/u);
    assert.throws(() => rooms.postGameSystemNotice('r_1', ''), /text/u);
    assert.throws(
      () => rooms.postGameMove('r_1', { gameKey: 'bad key', payload: {} }),
      /gameKey/u,
    );
    assert.equal(calls.length, 0);
  });
});
