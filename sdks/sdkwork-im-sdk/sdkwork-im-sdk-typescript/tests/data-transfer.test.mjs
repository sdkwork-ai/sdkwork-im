import { describe, it } from 'node:test';
import assert from 'node:assert/strict';

import {
  ImDataModule,
  decodeDataPayload,
  encodeDataPayload,
} from '../dist/data-module.js';
import {
  IM_DATA_PROFILE_METADATA_KEYS,
  createImGameDataChannelBody,
  createImGameDataEnvelope,
  parseImGameDataEnvelope,
  resolveImDataGameProfile,
} from '../dist/data-scenarios.js';
import { ImSdkClient } from '../dist/sdk.js';
import { createImDataStream } from '../dist/data-stream.js';
import {
  encodeCcpBusinessFrame,
  resolveCcpAuthOkUdpSessionToken,
} from '../dist/ccp-wire.js';

function fnv1a64(bytes) {
  const prime = 0x100000001b3n;
  const mask = 0xffffffffffffffffn;
  let hash = 0xcbf29ce484222325n;
  for (const byte of bytes) {
    hash ^= BigInt(byte);
    hash = (hash * prime) & mask;
  }
  return hash.toString();
}

describe('data transfer SDK module', () => {
  it('encodes and decodes binary payloads', () => {
    const bytes = Uint8Array.from([0, 1, 2, 127, 128, 255]);
    const encoded = encodeDataPayload(bytes);
    assert.deepEqual(decodeDataPayload(encoded), bytes);
    assert.deepEqual(decodeDataPayload(encodeDataPayload('hello')), new TextEncoder().encode('hello'));
  });

  it('wraps generated data channel operations with string int64 fields', async () => {
    const calls = [];
    const port = {
      channels: {
        list: async (params) => { calls.push(['list', params]); return { items: [], pageInfo: { mode: 'cursor', hasMore: false } }; },
        create: async (body) => { calls.push(['create', body]); return { channelId: 'dch_1', ...body }; },
        retrieve: async (channelId) => { calls.push(['retrieve', channelId]); return { channelId }; },
        update: async (channelId, body) => { calls.push(['update', channelId, body]); return { channelId }; },
        delete: async (channelId) => { calls.push(['delete', channelId]); },
        ack: async (channelId, body) => { calls.push(['ack', channelId, body]); return { channelId, ackedSeq: body.ackedSeq, trimmedThroughSeq: '0' }; },
        members: {
          list: async (channelId) => { calls.push(['members.list', channelId]); return { items: [], pageInfo: { mode: 'cursor', hasMore: false } }; },
          create: async (channelId, body) => { calls.push(['members.create', channelId, body]); return { channelId, principalId: body.principalId, principalKind: 'user', role: body.role ?? 'member', joinedAtMs: '0' }; },
          delete: async (channelId, principalId) => { calls.push(['members.delete', channelId, principalId]); },
        },
        messages: {
          list: async (channelId, params) => { calls.push(['messages.list', channelId, params]); return { channelId, items: [], pageInfo: { mode: 'cursor', hasMore: false }, trimmedThroughSeq: '0', ackedSeq: '0' }; },
          create: async (channelId, body) => { calls.push(['messages.create', channelId, body]); return { duplicate: false, deliveredLinks: '0', droppedLinks: '0', message: {} }; },
        },
      },
      stats: {
        retrieve: async () => ({ channelCount: '1' }),
      },
    };
    const module = new ImDataModule(port);
    await module.createDirectChannel('peer-1', { deliveryClass: 'standard', ttlMs: 5000 });
    assert.equal(calls.at(-1)[1].mode, 'direct');
    assert.equal(calls.at(-1)[1].ttlMs, '5000');
    await module.createBroadcastChannel('arena', { deliveryClass: 'realtime' });
    assert.equal(calls.at(-1)[1].mode, 'broadcast');
    await module.publishBytes('dch_1', 'hello', { ttlMs: 1500, clientMessageId: 'c1' });
    assert.equal(calls.at(-1)[2].payload, encodeDataPayload('hello'));
    assert.equal(calls.at(-1)[2].ttlMs, '1500');
    await module.publishJson('dch_1', { x: 10, y: 20 }, { clientMessageId: 'json-1' });
    assert.equal(calls.at(-1)[2].payload, encodeDataPayload('{"x":10,"y":20}'));
    assert.equal(calls.at(-1)[2].contentType, 'application/json');
    assert.equal(calls.at(-1)[2].clientMessageId, 'json-1');
    await module.ack('dch_1', 7n);
    assert.equal(calls.at(-1)[2].ackedSeq, '7');
    await module.joinBroadcastChannel('dch_1', 'user-2');
    assert.deepEqual(calls.at(-1)[2], { principalId: 'user-2', role: 'subscriber' });
    assert.equal((await module.stats()).channelCount, '1');
  });

  it('exposes data channel operations through the composed ImSdkClient', async () => {
    const requests = [];
    const originalFetch = globalThis.fetch;
    globalThis.fetch = async (url, options = {}) => {
      requests.push({ url: String(url), method: options.method, body: options.body });
      return new Response(JSON.stringify({
        code: 0,
        data: {
          item: {
            channelId: 'dch_http_1',
            tenantId: '100001',
            organizationId: '0',
            mode: 'direct',
            deliveryClass: 'realtime',
            allowedProtocols: ['udp', 'tcp'],
            maxMembers: 2,
            maxPayloadBytes: '32768',
            ttlMs: '5000',
            maxRetainedMessages: 256,
            createdBy: 'user-1',
            createdAtMs: '1',
            updatedAtMs: '1',
          },
        },
        traceId: 'trace-data',
      }), { status: 201, headers: { 'Content-Type': 'application/json' } });
    };
    try {
      const client = new ImSdkClient({ apiBaseUrl: 'http://127.0.0.1:18079', apiKey: 'im-key' });
      const channel = await client.data.createDirectChannel('user-2', {
        deliveryClass: 'realtime',
        ttlMs: 5000,
      });
      assert.equal(channel.channelId, 'dch_http_1');
      assert.equal(requests[0].url, 'http://127.0.0.1:18079/im/v3/api/data/channels');
      assert.equal(requests[0].method, 'POST');
      const body = JSON.parse(requests[0].body);
      assert.equal(body.mode, 'direct');
      assert.equal(body.directPeerPrincipalId, 'user-2');
      assert.equal(body.ttlMs, '5000');
    } finally {
      globalThis.fetch = originalFetch;
    }
  });

  it('resolves the UDP data session token from auth_ok', () => {
    const envelope = encodeCcpBusinessFrame(
      'cc.control.auth_ok.v1',
      'control',
      { type: 'auth_ok', data: { udp_session_token: 'udp_abc', udp_session_ttl_secs: 300 } },
      'Udp1',
    );
    assert.equal(resolveCcpAuthOkUdpSessionToken(envelope), 'udp_abc');
  });
});

describe('data stream client', () => {
  it('flushes subscriptions after ready and sends normalized publish requests', () => {
    const sent = [];
    let ready = false;
    let udpToken;
    const stream = createImDataStream({
      send: (schema, kind, payload) => sent.push({ schema, kind, payload }),
      isReady: () => ready,
      getUdpSessionToken: () => udpToken,
      isUdpTransport: () => true,
    });
    stream.subscribe(['dch_a', 'dch_b', 'dch_a']);
    assert.equal(sent.length, 0);
    ready = true;
    udpToken = 'udp_token_1';
    stream.markReady();
    assert.equal(sent.length, 1);
    assert.equal(sent[0].schema, 'cc.data.subscribe.v1');
    assert.deepEqual(sent[0].payload.channelIds, ['dch_a', 'dch_b']);
    assert.equal(sent[0].payload.dataSessionToken, 'udp_token_1');

    const clientMessageId = stream.publish('dch_a', Uint8Array.from([1, 2, 3]), {
      deliveryClass: 'realtime',
      protocol: 'udp',
      ttlMs: 1000,
      contentType: 'application/octet-stream',
    });
    assert.ok(clientMessageId);
    assert.equal(sent.at(-1).schema, 'cc.data.publish.v1');
    assert.equal(sent.at(-1).payload.payload, encodeDataPayload(Uint8Array.from([1, 2, 3])));
    assert.equal(sent.at(-1).payload.ttlMs, '1000');
    assert.equal(sent.at(-1).payload.dataSessionToken, 'udp_token_1');

    stream.pull('dch_a', 12, 50);
    assert.equal(sent.at(-1).payload.afterSeq, '12');
    stream.ack('dch_a', '13');
    assert.equal(sent.at(-1).kind, 'ack');
    assert.equal(sent.at(-1).payload.ackedSeq, '13');
    stream.publishJson('dch_a', { tick: 7 }, { protocol: 'udp' });
    assert.equal(sent.at(-1).payload.contentType, 'application/json');
    assert.equal(sent.at(-1).payload.payload, encodeDataPayload('{"tick":7}'));
  });

  it('chunks large live stream publishes and rejects payloads above the maximum', () => {
    const sent = [];
    const stream = createImDataStream({
      send: (schema, kind, payload) => sent.push({ schema, kind, payload }),
      isReady: () => true,
      getUdpSessionToken: () => undefined,
      isUdpTransport: () => false,
    });
    const bytes = Uint8Array.from({ length: 100 * 1024 }, (_, index) => index % 251);
    const clientMessageId = stream.publish('dch_1', bytes, {
      clientMessageId: 'chunked-1',
      deliveryClass: 'standard',
      protocol: 'websocket',
    });
    assert.equal(clientMessageId, 'chunked-1');
    assert.equal(sent.length, 4);
    const uploadId = sent[0].payload.uploadId;
    const checksum = fnv1a64(bytes);
    const reassembled = [];
    for (const [index, item] of sent.entries()) {
      assert.equal(item.schema, 'cc.data.publish.chunk.v1');
      assert.equal(item.kind, 'cmd');
      assert.equal(item.payload.type, 'data.publish.chunk');
      assert.equal(item.payload.uploadId, uploadId);
      assert.equal(item.payload.channelId, 'dch_1');
      assert.equal(item.payload.chunkIndex, index);
      assert.equal(item.payload.chunkCount, 4);
      assert.equal(item.payload.totalBytes, String(bytes.length));
      assert.equal(item.payload.checksum, checksum);
      assert.equal(item.payload.clientMessageId, 'chunked-1');
      assert.equal(item.payload.deliveryClass, 'standard');
      assert.equal(item.payload.protocol, 'websocket');
      reassembled.push(...decodeDataPayload(item.payload.payload));
    }
    assert.deepEqual(Uint8Array.from(reassembled), bytes);
    assert.equal(
      stream.handleInboundFrame({ type: 'data.publish.chunk_ack', uploadId, chunkIndex: 0, chunkCount: 4 }),
      true,
    );

    const udpSent = [];
    const udpStream = createImDataStream({
      send: (schema, kind, payload) => udpSent.push({ schema, kind, payload }),
      isReady: () => true,
      getUdpSessionToken: () => 'udp_token_1',
      isUdpTransport: () => true,
    });
    udpStream.publish('dch_udp', new Uint8Array(32 * 1024 + 1));
    assert.equal(udpSent.length, 2);
    assert.ok(udpSent.every((item) => item.payload.dataSessionToken === 'udp_token_1'));

    assert.throws(
      () => stream.publish('dch_1', new Uint8Array(8 * 1024 * 1024 + 1)),
      /publishBytes/,
    );
  });

  it('dispatches data frames, windows, ack, published and error payloads', () => {
    const stream = createImDataStream({
      send: () => {},
      isReady: () => true,
      getUdpSessionToken: () => undefined,
      isUdpTransport: () => false,
    });
    const frames = [];
    const windows = [];
    const published = [];
    const errors = [];
    stream.onFrame((event) => frames.push(event));
    stream.onWindow((event) => windows.push(event));
    stream.onPublished((event) => published.push(event));
    stream.onError((event) => errors.push(event));

    const message = {
      messageId: 'msg_1',
      channelId: 'dch_1',
      seq: '5',
      senderPrincipalId: 'user-1',
      senderPrincipalKind: 'user',
      deliveryClass: 'realtime',
      protocol: 'udp',
      priority: 0,
      contentType: 'application/octet-stream',
      payload: encodeDataPayload('tick'),
      payloadBytes: '4',
      createdAtMs: '100',
      checksum: '1',
    };
    assert.equal(stream.handleInboundFrame({ type: 'data.frame', channelMode: 'group', frame: message }), true);
    assert.equal(frames.length, 1);
    assert.equal(frames[0].channelId, 'dch_1');
    assert.equal(new TextDecoder().decode(decodeDataPayload(frames[0].message.payload)), 'tick');

    stream.handleInboundFrame({ type: 'data.window', channelId: 'dch_1', items: [message], nextAfterSeq: '5', hasMore: false, trimmedThroughSeq: '0', ackedSeq: '0' });
    assert.equal(windows.length, 1);
    assert.equal(windows[0].items.length, 1);

    stream.handleInboundFrame({ type: 'data.published', duplicate: false, deliveredLinks: '2', droppedLinks: '0', message });
    assert.equal(published.length, 1);
    assert.equal(published[0].deliveredLinks, '2');
    assert.equal(published[0].payloadOmitted, undefined);
    stream.handleInboundFrame({
      type: 'data.published',
      duplicate: false,
      deliveredLinks: '0',
      droppedLinks: '1',
      payloadOmitted: true,
      message: { ...message, payload: '', payloadBytes: '4' },
    });
    assert.equal(published.length, 2);
    assert.equal(published[1].payloadOmitted, true);
    assert.equal(published[1].message.payload, '');

    stream.handleInboundFrame({ type: 'error', code: 'data_rate_limited', message: 'slow down', retryAfterMs: '50' });
    assert.equal(errors.length, 1);
    assert.equal(errors[0].code, 'data_rate_limited');

    assert.equal(stream.handleInboundFrame({ type: 'event.window', window: { items: [] } }), false);
  });

  it('reassembles fragmented UDP frames out of order and validates checksum', () => {
    const stream = createImDataStream({
      send: () => {},
      isReady: () => true,
      getUdpSessionToken: () => undefined,
      isUdpTransport: () => true,
    });
    const frames = [];
    const errors = [];
    stream.onFrame((event) => frames.push(event));
    stream.onError((event) => errors.push(event));
    const bytes = Uint8Array.from({ length: 2500 }, (_, index) => index % 251);
    const chunks = [bytes.subarray(0, 1000), bytes.subarray(1000, 2000), bytes.subarray(2000, 2500)];
    const checksum = fnv1a64(bytes);
    const base = {
      type: 'data.fragment',
      channelId: 'dch_udp',
      channelMode: 'group',
      messageId: 'dmsg_frag',
      seq: '9',
      senderPrincipalId: 'player-1',
      senderPrincipalKind: 'user',
      deliveryClass: 'realtime',
      protocol: 'udp',
      priority: 0,
      contentType: 'application/octet-stream',
      createdAtMs: '1000',
      totalBytes: String(bytes.length),
      checksum,
      fragmentCount: chunks.length,
    };
    for (const [index, chunk] of [chunks[2], chunks[0], chunks[1]].entries()) {
      const originalIndex = [2, 0, 1][index];
      stream.handleInboundFrame({
        ...base,
        fragmentIndex: originalIndex,
        payload: encodeDataPayload(chunk),
      });
    }
    assert.equal(errors.length, 0);
    assert.equal(frames.length, 1);
    assert.equal(frames[0].message.messageId, 'dmsg_frag');
    assert.deepEqual(decodeDataPayload(frames[0].message.payload), bytes);
    assert.equal(frames[0].message.payloadBytes, String(bytes.length));

    stream.handleInboundFrame({
      ...base,
      messageId: 'dmsg_bad',
      fragmentCount: 1,
      fragmentIndex: 0,
      totalBytes: '3',
      checksum: '1',
      payload: encodeDataPayload(Uint8Array.from([1, 2, 3])),
    });
    assert.equal(errors.at(-1).code, 'data_fragment_invalid');
  });
});

describe('game data transfer profiles', () => {
  it('resolves uniform scenario defaults and reserved metadata for game profiles', () => {
    const realtime = resolveImDataGameProfile({
      gameKey: 'moba-arena',
      scenario: 'realtime-state',
      schema: 'game.moba.position.v1',
      maxMembers: 10,
      maxPayloadBytes: 4096,
      metadata: { 'moba.region': 'cn-east' },
    });
    assert.equal(realtime.mode, 'group');
    assert.equal(realtime.deliveryClass, 'realtime');
    assert.deepEqual(realtime.allowedProtocols, ['udp', 'tcp', 'quic', 'websocket']);
    assert.equal(realtime.metadata[IM_DATA_PROFILE_METADATA_KEYS.gameKey], 'moba-arena');
    assert.equal(realtime.metadata[IM_DATA_PROFILE_METADATA_KEYS.scenario], 'realtime-state');
    assert.equal(realtime.metadata[IM_DATA_PROFILE_METADATA_KEYS.schema], 'game.moba.position.v1');
    assert.equal(realtime.metadata[IM_DATA_PROFILE_METADATA_KEYS.schemaVersion], '1');
    assert.equal(realtime.metadata['moba.region'], 'cn-east');
    assert.equal(realtime.maxPayloadBytes, '4096');

    const announcement = createImGameDataChannelBody({
      gameKey: 'world',
      scenario: 'broadcast-announcement',
      schema: 'game.world.notice.v1',
      schemaVersion: 2,
    });
    assert.equal(announcement.mode, 'broadcast');
    assert.equal(announcement.deliveryClass, 'standard');
    assert.deepEqual(announcement.allowedProtocols, ['tcp', 'websocket']);
    assert.equal(announcement.metadata[IM_DATA_PROFILE_METADATA_KEYS.schemaVersion], '2');

    const snapshot = resolveImDataGameProfile({
      gameKey: 'replay',
      scenario: 'bulk-snapshot',
      schema: 'game.replay.snapshot.v1',
    });
    assert.equal(snapshot.deliveryClass, 'bulk');

    const reliable = resolveImDataGameProfile({
      gameKey: 'chess',
      scenario: 'reliable-event',
      schema: 'game.chess.move.v1',
      mode: 'direct',
      directPeerPrincipalId: 'player-2',
    });
    assert.equal(reliable.mode, 'direct');
    assert.equal(reliable.directPeerPrincipalId, 'player-2');
    assert.equal(reliable.deliveryClass, 'standard');
  });

  it('rejects invalid scenario, schema, and reserved metadata overrides', () => {
    assert.throws(
      () => resolveImDataGameProfile({ gameKey: 'chess', scenario: 'realtime-state', schema: 'game.chess.move.v1', deliveryClass: 'standard' }),
      /requires deliveryClass/u,
    );
    assert.throws(
      () => resolveImDataGameProfile({ gameKey: 'world', scenario: 'broadcast-announcement', schema: 'game.world.notice.v1', mode: 'group' }),
      /requires mode/u,
    );
    assert.throws(
      () => resolveImDataGameProfile({ gameKey: 'chess', scenario: 'reliable-event', schema: 'Game.Chess.Move' }),
      /must match/u,
    );
    assert.throws(
      () => resolveImDataGameProfile({ gameKey: 'chess', scenario: 'reliable-event', schema: 'game.chess.move.v1', schemaVersion: 0 }),
      /positive integer/u,
    );
    assert.throws(
      () => resolveImDataGameProfile({
        gameKey: 'chess',
        scenario: 'reliable-event',
        schema: 'game.chess.move.v1',
        metadata: { 'sdkwork.game.key': 'override' },
      }),
      /managed by the game data profile helper/u,
    );
    assert.throws(
      () => resolveImDataGameProfile({
        gameKey: 'chess',
        scenario: 'reliable-event',
        schema: 'game.chess.move.v1',
        mode: 'direct',
      }),
      /directPeerPrincipalId/u,
    );
  });

  it('creates game channels and publishes uniform envelopes through ImDataModule', async () => {
    const calls = [];
    const port = {
      channels: {
        list: async () => ({ items: [], pageInfo: { mode: 'cursor', hasMore: false } }),
        create: async (body) => { calls.push(['create', body]); return { channelId: 'dch_game', ...body }; },
        retrieve: async () => ({ channelId: 'dch_game' }),
        update: async () => ({ channelId: 'dch_game' }),
        delete: async () => {},
        ack: async () => ({ channelId: 'dch_game', ackedSeq: '0', trimmedThroughSeq: '0' }),
        members: { list: async () => ({ items: [], pageInfo: { mode: 'cursor', hasMore: false } }), create: async () => ({}), delete: async () => {} },
        messages: {
          list: async () => ({ channelId: 'dch_game', items: [], pageInfo: { mode: 'cursor', hasMore: false }, trimmedThroughSeq: '0', ackedSeq: '0' }),
          create: async (channelId, body) => { calls.push(['publish', channelId, body]); return { duplicate: false, deliveredLinks: '0', droppedLinks: '0', message: {} }; },
        },
      },
      stats: { retrieve: async () => ({ channelCount: '1' }) },
    };
    const module = new ImDataModule(port);
    const profile = {
      gameKey: 'chess',
      scenario: 'reliable-event',
      schema: 'game.chess.move.v1',
      schemaVersion: 1,
      maxMembers: 2,
      maxPayloadBytes: 32768,
      maxRetainedMessages: 128,
      ttlMs: 60000,
    };
    const channel = await module.createGameChannel(profile);
    assert.equal(channel.channelId, 'dch_game');
    const createBody = calls[0][1];
    assert.equal(createBody.mode, 'group');
    assert.equal(createBody.deliveryClass, 'standard');
    assert.equal(createBody.maxMembers, 2);
    assert.equal(createBody.maxPayloadBytes, '32768');
    assert.equal(createBody.maxRetainedMessages, 128);
    assert.equal(createBody.ttlMs, '60000');
    assert.equal(createBody.metadata['sdkwork.game.key'], 'chess');

    await module.publishGameJson('dch_game', profile, { from: 'e2', to: 'e4' }, { clientMessageId: 'move-1' });
    const publishCall = calls[1];
    assert.equal(publishCall[0], 'publish');
    assert.equal(publishCall[1], 'dch_game');
    assert.equal(publishCall[2].contentType, 'application/json');
    assert.equal(publishCall[2].clientMessageId, 'move-1');
    const envelope = JSON.parse(decodeDataPayload(publishCall[2].payload) instanceof Uint8Array
      ? new TextDecoder().decode(decodeDataPayload(publishCall[2].payload))
      : String(decodeDataPayload(publishCall[2].payload)));
    assert.equal(envelope.schema, 'game.chess.move.v1');
    assert.equal(envelope.schemaVersion, 1);
    assert.equal(envelope.gameKey, 'chess');
    assert.deepEqual(envelope.payload, { from: 'e2', to: 'e4' });
    assert.match(envelope.sentAtMs, /^[0-9]+$/u);

    const directEnvelope = createImGameDataEnvelope(profile, { tick: 1 }, { sentAtMs: 42n });
    assert.equal(directEnvelope.sentAtMs, '42');

    const parsed = parseImGameDataEnvelope(JSON.stringify(directEnvelope));
    assert.equal(parsed.schema, 'game.chess.move.v1');
    assert.equal(parsed.schemaVersion, 1);
    assert.equal(parsed.gameKey, 'chess');
    assert.equal(parsed.sentAtMs, '42');
    assert.deepEqual(parsed.payload, { tick: 1 });
    assert.throws(() => parseImGameDataEnvelope('{}'), /must match/u);
    assert.throws(
      () => parseImGameDataEnvelope({ schema: 'game.x', schemaVersion: 1, gameKey: 'chess', sentAtMs: '1' }),
      /requires payload/u,
    );
  });
});
