import { describe, it } from 'node:test';
import assert from 'node:assert/strict';

import {
  CloudAppUserClient,
  CloudServerClient,
  ImSdkClient,
  createCloudAppUserClient,
  createCloudServerClient,
  createSdkworkIamClient,
} from '../dist/index.js';

const BASE_URL = 'https://im.example.test';
const SERVER_KEY = 'imsk_c2Rrd29yay1pbQ.dGVzdC1zZWNyZXQ';
const APP_USER_TOKEN = 'imut.eyJ2IjoxfQ.signature';

function cloudUser(overrides = {}) {
  return {
    userId: 'alice',
    nickname: 'Alice',
    gender: 'unknown',
    profile: {},
    customFields: {},
    tags: [],
    status: 'active',
    platformUserId: 'platform-alice',
    createdAt: '2026-12-29T00:00:00Z',
    updatedAt: '2026-12-29T00:00:00Z',
    ...overrides,
  };
}

function jsonResponse(payload, status = 200) {
  return new Response(JSON.stringify(payload), {
    status,
    headers: { 'Content-Type': 'application/json' },
  });
}

async function withMockFetch(handler, run) {
  const originalFetch = globalThis.fetch;
  const requests = [];
  globalThis.fetch = async (url, options = {}) => {
    const request = {
      url: String(url),
      method: options.method ?? 'GET',
      headers: new Headers(options.headers),
      body: typeof options.body === 'string' ? options.body : undefined,
    };
    requests.push(request);
    return handler(request);
  };
  try {
    await run(requests);
  } finally {
    globalThis.fetch = originalFetch;
  }
}

describe('IM Cloud multi-tenant SDK facade', () => {
  it('rejects mixed or mis-prefixed credential modes before dispatch', () => {
    assert.throws(
      () => new CloudServerClient({ baseUrl: BASE_URL, serverKey: APP_USER_TOKEN }),
      /imsk_/u,
    );
    assert.throws(
      () => new CloudAppUserClient({ baseUrl: BASE_URL, appUserToken: SERVER_KEY }),
      /imut\./u,
    );
    assert.throws(
      () => createSdkworkIamClient({ baseUrl: BASE_URL, apiKey: SERVER_KEY }),
      /authToken \+ accessToken/u,
    );
    assert.throws(
      () => createSdkworkIamClient({ baseUrl: BASE_URL, authToken: 'auth-token' }),
      /authToken and accessToken/u,
    );
    assert.throws(
      () => createSdkworkIamClient({ baseUrl: BASE_URL, tokenManager: {} }),
      /tokenManager\/tokenProvider/u,
    );
    const iamClient = createSdkworkIamClient({
      baseUrl: BASE_URL,
      authToken: 'auth-token',
      accessToken: 'access-token',
    });
    assert.ok(iamClient instanceof ImSdkClient);
    assert.ok(iamClient.cloud);
    assert.equal(typeof iamClient.cloud.cloudClient.me.retrieve, 'function');
    const providerClient = createSdkworkIamClient({
      baseUrl: BASE_URL,
      tokenManager: {
        getAccessToken: () => 'access-token',
        getAuthToken: () => 'auth-token',
      },
    });
    assert.ok(providerClient instanceof ImSdkClient);
  });

  it('uses server key only for server-side user profile updates and token issuance', async () => {
    await withMockFetch((request) => {
      if (request.method === 'PATCH' && request.url.endsWith('/im/v3/api/cloud/users/alice')) {
        return jsonResponse({
          code: 0,
          data: { item: cloudUser({ nickname: 'Alice Updated', tags: ['vip'] }) },
        });
      }
      if (request.method === 'POST' && request.url.endsWith('/im/v3/api/cloud/users/alice/tokens')) {
        return jsonResponse({
          code: 0,
          data: {
            item: {
              userId: 'alice',
              sessionId: 'sess-1',
              deviceId: 'device-1',
              token: APP_USER_TOKEN,
              expiresAt: '2027-01-01T00:00:00Z',
            },
          },
        });
      }
      return jsonResponse({ code: 404, message: 'unexpected route' }, 404);
    }, async (requests) => {
      const client = createCloudServerClient({ baseUrl: `${BASE_URL}/`, serverKey: SERVER_KEY });
      assert.ok(client instanceof CloudServerClient);
      const updated = await client.updateUserProfile('alice', {
        nickname: 'Alice Updated',
        tags: ['vip'],
      });
      assert.equal(updated.nickname, 'Alice Updated');
      assert.deepEqual(updated.tags, ['vip']);

      const token = await client.issueUserToken('alice', { deviceId: 'device-1' });
      assert.equal(token.token, APP_USER_TOKEN);
      assert.equal(token.sessionId, 'sess-1');

      assert.equal(requests.length, 2);
      const [updateRequest, tokenRequest] = requests;
      assert.equal(updateRequest.method, 'PATCH');
      assert.equal(updateRequest.url, `${BASE_URL}/im/v3/api/cloud/users/alice`);
      assert.equal(updateRequest.headers.get('x-api-key'), SERVER_KEY);
      assert.equal(updateRequest.headers.get('authorization'), null);
      assert.equal(updateRequest.headers.get('access-token'), null);
      assert.deepEqual(JSON.parse(updateRequest.body), {
        nickname: 'Alice Updated',
        tags: ['vip'],
      });
      assert.equal(tokenRequest.method, 'POST');
      assert.equal(tokenRequest.headers.get('x-api-key'), SERVER_KEY);
      assert.deepEqual(JSON.parse(tokenRequest.body), { deviceId: 'device-1' });
    });
  });

  it('pages through sync events and refreshes profile on user.updated', async () => {
    await withMockFetch((request) => {
      if (request.url.includes('/im/v3/api/cloud/client/sync')) {
        if (request.url.endsWith('since=0&page_size=1')) {
          return jsonResponse({
            code: 0,
            data: {
              items: [{
                eventSeq: '1',
                eventType: 'message.created',
                payload: { conversationId: 'c1' },
                createdAt: '2026-12-29T00:00:00Z',
              }],
              pageInfo: { mode: 'cursor', hasMore: true, nextCursor: '1' },
            },
          });
        }
        if (request.url.endsWith('since=1&page_size=1')) {
          return jsonResponse({
            code: 0,
            data: {
              items: [{
                eventSeq: '2',
                eventType: 'user.updated',
                payload: { userId: 'alice' },
                createdAt: '2026-12-29T00:00:01Z',
              }],
              pageInfo: { mode: 'cursor', hasMore: false, nextCursor: '2' },
            },
          });
        }
        return jsonResponse({
          code: 0,
          data: {
            items: [],
            pageInfo: { mode: 'cursor', hasMore: false, nextCursor: '2' },
          },
        });
      }
      if (request.url.endsWith('/im/v3/api/cloud/client/me')) {
        return jsonResponse({
          code: 0,
          data: { item: cloudUser({ nickname: 'Alice From Cloud' }) },
        });
      }
      return jsonResponse({ code: 404, message: 'unexpected route' }, 404);
    }, async (requests) => {
      const client = createCloudAppUserClient({
        baseUrl: BASE_URL,
        appUserToken: APP_USER_TOKEN,
      });
      assert.ok(client instanceof CloudAppUserClient);

      const first = await client.syncProfile({ since: '0', pageSize: 1 });
      assert.equal(first.profileUpdated, true);
      assert.equal(first.profile.nickname, 'Alice From Cloud');
      assert.equal(first.nextEventSeq, '2');
      assert.equal(first.hasMore, false);
      assert.equal(first.events.length, 2);
      assert.equal(first.events[1].eventType, 'user.updated');

      const second = await client.syncProfile({ since: first.nextEventSeq, pageSize: 20 });
      assert.equal(second.profileUpdated, false);
      assert.equal(second.nextEventSeq, '2');
      assert.equal(second.events.length, 0);
      assert.equal(second.hasMore, false);

      assert.equal(requests.length, 5);
      for (const request of requests) {
        assert.equal(request.headers.get('authorization'), `Bearer ${APP_USER_TOKEN}`);
        assert.equal(request.headers.get('access-token'), APP_USER_TOKEN);
        assert.equal(request.headers.get('x-api-key'), null);
      }
      assert.equal(
        requests[0].url,
        `${BASE_URL}/im/v3/api/cloud/client/sync?since=0&page_size=1`,
      );
      assert.equal(
        requests[1].url,
        `${BASE_URL}/im/v3/api/cloud/client/sync?since=1&page_size=1`,
      );
      assert.equal(requests[2].url, `${BASE_URL}/im/v3/api/cloud/client/me`);
      assert.equal(
        requests[3].url,
        `${BASE_URL}/im/v3/api/cloud/client/sync?since=2&page_size=20`,
      );
      assert.equal(requests[4].url, `${BASE_URL}/im/v3/api/cloud/client/me`);

      // Bounded page walk reports hasMore instead of looping unboundedly.
      const limitedRequests = [];
      await withMockFetch((request) => {
        limitedRequests.push(request.url);
        if (request.url.endsWith('/me')) {
          return jsonResponse({
            code: 0,
            data: { item: cloudUser({ nickname: 'Alice From Cloud' }) },
          });
        }
        return jsonResponse({
          code: 0,
          data: {
            items: [{
              eventSeq: '9',
              eventType: 'conversation.updated',
              payload: {},
              createdAt: '2026-12-29T00:00:02Z',
            }],
            pageInfo: { mode: 'cursor', hasMore: true, nextCursor: '9' },
          },
        });
      }, async () => {
        const bounded = await client.syncProfile({
          since: '0',
          pageSize: 1,
          maxPages: 2,
        });
        assert.equal(bounded.hasMore, true);
        assert.equal(bounded.profileUpdated, false);
        assert.equal(bounded.events.length, 2);
      });
      assert.equal(
        limitedRequests.filter((url) => url.includes('/sync')).length,
        2,
        'syncProfile must honor maxPages bound',
      );
    });
  });

  it('supports IM Cloud game room lifecycle for server keys and app users', async () => {
    const room = {
      roomId: 'imgroom_1',
      conversationId: 'imgroom_1',
      gameId: 'chess',
      name: 'Lobby 1',
      ownerUserId: 'owner',
      status: 'active',
      memberCount: '2',
      maxMembers: '8',
      metadata: { tier: 'gold' },
      createdAt: '2027-01-02T00:00:00Z',
      updatedAt: '2027-01-02T00:00:00Z',
    };
    await withMockFetch((request) => {
      if (
        request.method === 'POST'
        && request.url.endsWith('/im/v3/api/cloud/game_rooms')
      ) {
        return jsonResponse({ code: 0, data: { item: room } }, 201);
      }
      if (
        request.method === 'GET'
        && request.url.includes('/im/v3/api/cloud/game_rooms?')
      ) {
        return jsonResponse({
          code: 0,
          data: { items: [room], pageInfo: { mode: 'cursor', hasMore: false } },
        });
      }
      if (
        request.method === 'PATCH'
        && request.url.endsWith('/im/v3/api/cloud/game_rooms/imgroom_1')
      ) {
        return jsonResponse({ code: 0, data: { item: { ...room, name: 'Lobby 2' } } });
      }
      if (
        request.method === 'DELETE'
        && request.url.endsWith('/im/v3/api/cloud/game_rooms/imgroom_1')
      ) {
        return new Response(null, { status: 204 });
      }
      if (
        request.method === 'GET'
        && request.url.includes('/im/v3/api/cloud/client/game_rooms?')
      ) {
        return jsonResponse({
          code: 0,
          data: { items: [room], pageInfo: { mode: 'cursor', hasMore: false } },
        });
      }
      if (
        request.method === 'POST'
        && request.url.endsWith('/im/v3/api/cloud/client/game_rooms/imgroom_1/join')
      ) {
        return jsonResponse({ code: 0, data: { item: { ...room, memberCount: '3' } } });
      }
      if (
        request.method === 'POST'
        && request.url.endsWith('/im/v3/api/cloud/client/game_rooms/imgroom_1/leave')
      ) {
        return jsonResponse({ code: 0, data: { item: { ...room, memberCount: '2' } } });
      }
      return jsonResponse({ code: 404, message: 'unexpected route' }, 404);
    }, async (requests) => {
      const server = createCloudServerClient({ baseUrl: BASE_URL, serverKey: SERVER_KEY });
      const created = await server.createGameRoom({
        gameId: 'chess',
        name: 'Lobby 1',
        ownerUserId: 'owner',
        memberUserIds: ['player'],
        maxMembers: '8',
        metadata: { tier: 'gold' },
      });
      assert.equal(created.roomId, 'imgroom_1');
      const page = await server.listGameRooms({ pageSize: 10, status: 'active' });
      assert.equal(page.items.length, 1);
      const updated = await server.updateGameRoom('imgroom_1', { name: 'Lobby 2' });
      assert.equal(updated.name, 'Lobby 2');
      await server.dissolveGameRoom('imgroom_1');

      const user = createCloudAppUserClient({
        baseUrl: BASE_URL,
        appUserToken: APP_USER_TOKEN,
      });
      const active = await user.listGameRooms({ pageSize: 5 });
      assert.equal(active.items[0].roomId, 'imgroom_1');
      const joined = await user.joinGameRoom('imgroom_1');
      assert.equal(joined.memberCount, '3');
      const left = await user.leaveGameRoom('imgroom_1');
      assert.equal(left.memberCount, '2');

      assert.equal(requests.length, 7);
      assert.ok(requests[0].url.endsWith('/im/v3/api/cloud/game_rooms'));
      assert.equal(JSON.parse(requests[0].body).maxMembers, '8');
      assert.equal(requests[0].headers.get('x-api-key'), SERVER_KEY);
      assert.equal(requests[3].method, 'DELETE');
      assert.equal(requests[4].headers.get('authorization'), `Bearer ${APP_USER_TOKEN}`);
      assert.equal(requests[4].headers.get('x-api-key'), null);
      assert.ok(requests[5].url.endsWith('/cloud/client/game_rooms/imgroom_1/join'));
      assert.ok(requests[6].url.endsWith('/cloud/client/game_rooms/imgroom_1/leave'));
    });
  });
});
