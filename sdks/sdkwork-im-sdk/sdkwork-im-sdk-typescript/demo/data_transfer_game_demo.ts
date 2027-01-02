import {
  ImSdkClient,
  createImGameDataEnvelope,
  decodeDataPayload,
  parseImGameDataEnvelope,
  type ImDataGameProfile,
  type ImDataGameScenario,
  type ImDataMessage,
} from '@sdkwork/im-sdk';

declare const process: {
  env: Record<string, string | undefined>;
  exitCode?: number;
};

function requireEnv(name: string, fallback?: string): string {
  const value = process.env[name] ?? fallback;
  if (!value || value.trim().length === 0) {
    throw new Error(`${name} is required.`);
  }
  return value.trim();
}

function demoGameKey(): string {
  const raw = (process.env.IM_GAME_KEY ?? 'sdkwork-demo').trim().toLowerCase();
  const normalized = raw.replace(/[^a-z0-9._-]+/gu, '-').replace(/^[^a-z0-9]+/u, '');
  return normalized.length > 0 ? normalized.slice(0, 64) : 'sdkwork-demo';
}

function profile(
  gameKey: string,
  suffix: string,
  scenario: ImDataGameScenario,
  schema: string,
  overrides: Partial<ImDataGameProfile> = {},
): ImDataGameProfile {
  return {
    gameKey,
    scenario,
    schema,
    name: `${gameKey}-${scenario}-${suffix}`,
    ...overrides,
  };
}

async function pullAndVerify(
  client: ImSdkClient,
  channelId: string,
): Promise<ImDataMessage[]> {
  const page = await client.data.listMessages(channelId, { pageSize: 20 });
  if (page.items.length === 0) {
    throw new Error(`channel ${channelId} has no retained messages to verify.`);
  }
  for (const message of page.items) {
    const envelope = parseImGameDataEnvelope(decodeDataPayload(message.payload));
    console.log(
      `  pulled seq=${message.seq} schema=${envelope.schema} v${envelope.schemaVersion} game=${envelope.gameKey}`,
    );
  }
  const latestSeq = page.items[page.items.length - 1]!.seq;
  await client.data.ack(channelId, latestSeq);
  return page.items;
}

async function runGameScenario(
  client: ImSdkClient,
  definition: ImDataGameProfile,
  payload: unknown,
  peerId: string,
  publishProtocol: 'udp' | 'tcp' | 'websocket' | 'http',
): Promise<string> {
  console.log(`\nScenario ${definition.scenario} (${definition.schema})`);
  const channel = await client.data.createGameChannel(definition);
  try {
    if (definition.mode === 'broadcast' || definition.mode === undefined) {
      if (definition.scenario === 'broadcast-announcement') {
        await client.data.joinBroadcastChannel(channel.channelId, peerId);
      }
    } else if (definition.mode !== 'direct' && definition.scenario !== 'broadcast-announcement') {
      await client.data.addMember(channel.channelId, {
        principalId: peerId,
        role: 'member',
      });
    }

    const published = await client.data.publishGameJson(
      channel.channelId,
      definition,
      payload,
      {
        clientMessageId: `${definition.scenario}-${Date.now()}`,
        deliveryClass: definition.deliveryClass,
        protocol: publishProtocol,
      },
    );
    console.log(
      `  published seq=${published.message.seq} bytes=${published.message.payloadBytes} contentType=${published.message.contentType}`,
    );

    await pullAndVerify(client, channel.channelId);
    return channel.channelId;
  } finally {
    await client.data.deleteChannel(channel.channelId).catch((error: unknown) => {
      console.warn(`  cleanup failed for ${channel.channelId}:`, error);
    });
  }
}

async function runLiveStreamDemo(
  client: ImSdkClient,
  gameKey: string,
  suffix: string,
  peerId: string,
): Promise<void> {
  console.log('\nLive stream scenario (WebSocket CCP)');
  const liveProfile = profile(gameKey, `live-${suffix}`, 'reliable-event', 'game.demo.live-event.v1', {
    maxMembers: 8,
    maxPayloadBytes: '262144',
    maxRetainedMessages: 64,
  });
  const channel = await client.data.createGameChannel(liveProfile);
  let live: Awaited<ReturnType<ImSdkClient['connect']>> | undefined;
  let offFrame: (() => void) | undefined;
  let offError: (() => void) | undefined;
  try {
    await client.data.addMember(channel.channelId, { principalId: peerId, role: 'member' });
    live = await client.connect({
      deviceId: `ts-demo-${suffix}`,
    });
    const received = new Promise<void>((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('timed out waiting for live data.frame')), 10_000);
      offFrame = live!.data.onFrame((event) => {
        if (event.channelId !== channel.channelId) {
          return;
        }
        clearTimeout(timer);
        const envelope = parseImGameDataEnvelope(decodeDataPayload(event.message.payload));
        console.log(
          `  live frame seq=${event.message.seq} schema=${envelope.schema} payload=${JSON.stringify(envelope.payload)}`,
        );
        resolve();
      });
      offError = live!.data.onError((error) => {
        clearTimeout(timer);
        reject(new Error(`live data error: ${error.code} ${error.message}`));
      });
    });
    live.data.subscribe([channel.channelId]);
    live.data.publishJson(
      channel.channelId,
      createImGameDataEnvelope(liveProfile, { tick: 7, action: 'live-move' }),
      {
        clientMessageId: `live-${Date.now()}`,
        deliveryClass: 'standard',
        protocol: 'websocket',
      },
    );
    await received;
    await pullAndVerify(client, channel.channelId);
  } finally {
    offFrame?.();
    offError?.();
    live?.disconnect();
    await client.data.deleteChannel(channel.channelId).catch((error: unknown) => {
      console.warn(`  cleanup failed for ${channel.channelId}:`, error);
    });
  }
}

async function main(): Promise<void> {
  const baseUrl = requireEnv('IM_BASE_URL', 'http://127.0.0.1:28080');
  const authToken = requireEnv('IM_AUTH_TOKEN');
  const accessToken = requireEnv('IM_ACCESS_TOKEN');
  const peerId = requireEnv('IM_DEMO_PEER_ID', '2');
  const gameKey = demoGameKey();
  const suffix = Date.now().toString(36);

  const client = new ImSdkClient({
    apiBaseUrl: baseUrl,
    authToken,
    accessToken,
    transport: 'websocket',
  });

  console.log(`IM data transfer game demo base=${baseUrl} game=${gameKey}`);

  await runGameScenario(
    client,
    profile(gameKey, suffix, 'realtime-state', 'game.demo.direct-state.v1', {
      mode: 'direct',
      directPeerPrincipalId: peerId,
      allowedProtocols: ['udp', 'tcp'],
      ttlMs: '15000',
    }),
    { x: 10, y: 20, tick: 1 },
    peerId,
    'udp',
  );

  await runGameScenario(
    client,
    profile(gameKey, suffix, 'reliable-event', 'game.demo.match-event.v1', {
      mode: 'group',
      allowedProtocols: ['tcp', 'websocket', 'http'],
      maxMembers: 8,
      maxRetainedMessages: 128,
      metadata: { 'demo.owner': 'typescript-sdk' },
    }),
    { action: 'move', from: 'e2', to: 'e4', seq: 1 },
    peerId,
    'tcp',
  );

  await runGameScenario(
    client,
    profile(gameKey, suffix, 'bulk-snapshot', 'game.demo.replay-snapshot.v1', {
      mode: 'group',
      allowedProtocols: ['tcp', 'websocket', 'http'],
      maxPayloadBytes: '1048576',
      maxRetainedMessages: 16,
      metadata: { 'demo.compression': 'none' },
    }),
    {
      room: 'demo-room',
      tick: 120,
      entities: Array.from({ length: 256 }, (_, index) => ({
        id: `e-${index}`,
        x: index % 32,
        y: Math.floor(index / 32),
      })),
    },
    peerId,
    'tcp',
  );

  await runGameScenario(
    client,
    profile(gameKey, suffix, 'broadcast-announcement', 'game.demo.arena-notice.v1', {
      mode: 'broadcast',
      allowedProtocols: ['tcp', 'websocket'],
      maxMembers: 1024,
      metadata: { 'demo.channel': 'arena' },
    }),
    { event: 'season-start', season: 3 },
    peerId,
    'websocket',
  );

  if (process.env.IM_ENABLE_LIVE === '1') {
    await runLiveStreamDemo(client, gameKey, suffix, peerId);
  } else {
    console.log('\nSkipping live WebSocket scenario (set IM_ENABLE_LIVE=1 to enable).');
  }

  console.log('\nIM data transfer game demo completed.');
}

main().catch((error: unknown) => {
  console.error(error);
  process.exitCode = 1;
});
