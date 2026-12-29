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

  it('uses the application user token pair and syncs user.updated profile changes', async () => {
    await withMockFetch((request) => {
      if (request.url.includes('/im/v3/api/cloud/client/sync')) {
        if (request.url.endsWith('since=5&page_size=20')) {
          return jsonResponse({
            code: 0,
            data: {
              items: [{
                eventSeq: '6',
                eventType: 'user.updated',
                payload: { userId: 'alice' },
                createdAt: '2026-12-29T00:00:01Z',
              }],
              pageInfo: { mode: 'cursor', hasMore: false, nextCursor: '6' },
            },
          });
        }
        return jsonResponse({
          code: 0,
          data: {
            items: [],
            pageInfo: { mode: 'cursor', hasMore: false, nextCursor: '6' },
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

      const first = await client.syncProfile({ since: '5', pageSize: 20 });
      assert.equal(first.profileUpdated, true);
      assert.equal(first.profile.nickname, 'Alice From Cloud');
      assert.equal(first.nextEventSeq, '6');
      assert.equal(first.events.length, 1);
      assert.equal(first.events[0].eventType, 'user.updated');

      const second = await client.syncProfile({ since: first.nextEventSeq, pageSize: 20 });
      assert.equal(second.profileUpdated, false);
      assert.equal(second.nextEventSeq, '6');
      assert.equal(second.events.length, 0);

      assert.equal(requests.length, 4);
      for (const request of requests) {
        assert.equal(request.headers.get('authorization'), `Bearer ${APP_USER_TOKEN}`);
        assert.equal(request.headers.get('access-token'), APP_USER_TOKEN);
        assert.equal(request.headers.get('x-api-key'), null);
      }
      assert.equal(
        requests[0].url,
        `${BASE_URL}/im/v3/api/cloud/client/sync?since=5&page_size=20`,
      );
      assert.equal(requests[1].url, `${BASE_URL}/im/v3/api/cloud/client/me`);
      assert.equal(
        requests[2].url,
        `${BASE_URL}/im/v3/api/cloud/client/sync?since=6&page_size=20`,
      );
    });
  });
});
