import type { ImDataFrameEvent, ImDataPublishedEvent } from "@sdkwork/im-sdk";
import type { ImLiveConnection, ImLiveConnectionState, ImSdkClient } from "@sdkwork/im-mp-core/sdk";

export interface ImMpDemoFeature {
  readonly id: string;
  readonly title: string;
  readonly description: string;
  readonly routeId: string;
  readonly capability: string;
  readonly sdkOperations: readonly string[];
  readonly entry: string;
  readonly steps: readonly string[];
  readonly verification: string;
}

export const IM_MP_DEMO_ROUTE_NAMESPACE = "app.demo.im-mp";

const ENTRY = "src/index.ts";
const VERIFICATION = "node --test scripts/dev/sdkwork-im-app-demos.test.mjs";
const DEFAULT_WAIT_TIMEOUT_MS = 15_000;
const CHUNKED_PAYLOAD_BYTES = 100 * 1024;
const DEFAULT_DEVICE_ID = "mp-demo-device";

export const imMpDemoFeatures: readonly ImMpDemoFeature[] = [
  { id: "channel-direct", title: "Direct channel (1:1)", description: "Create or reuse a direct channel scoped to both principals.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.channel-direct`, capability: "data-transfer", sdkOperations: ["data.channels.create", "data.channels.retrieve"], entry: ENTRY, steps: ["Enter peer principal", "Create direct channel", "Publish realtime state", "Verify response"], verification: VERIFICATION },
  { id: "channel-group", title: "Group channel", description: "Create a group channel and add/remove members.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.channel-group`, capability: "data-transfer", sdkOperations: ["data.channels.create", "data.channels.members.create", "data.channels.members.list"], entry: ENTRY, steps: ["Create group channel", "Add member", "List members"], verification: VERIFICATION },
  { id: "channel-broadcast", title: "Broadcast channel", description: "Owner publishes announcements to subscribers who self-join.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.channel-broadcast`, capability: "data-transfer", sdkOperations: ["data.channels.create", "data.channels.members.create", "data.channels.messages.create"], entry: ENTRY, steps: ["Create broadcast channel", "Join as subscriber", "Publish broadcast"], verification: VERIFICATION },
  { id: "publish-bytes-json", title: "Publish bytes and JSON", description: "Publish binary or JSON payloads with tier and protocol hints.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.publish-bytes-json`, capability: "data-transfer", sdkOperations: ["data.channels.messages.create"], entry: ENTRY, steps: ["Select channel", "Publish JSON snapshot", "Inspect published result"], verification: VERIFICATION },
  { id: "pull-ack-recovery", title: "Pull and ACK recovery", description: "Pull retained messages with cursor pagination and acknowledge a sequence.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.pull-ack-recovery`, capability: "data-transfer", sdkOperations: ["data.channels.messages.list", "data.channels.ack"], entry: ENTRY, steps: ["Pull page", "Inspect pageInfo", "ACK last sequence"], verification: VERIFICATION },
  { id: "live-subscribe-frames", title: "Live subscribe and frames", description: "Connect the live CCP data stream and subscribe to channel pushes.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.live-subscribe-frames`, capability: "data-transfer", sdkOperations: ["cc.data.subscribe", "cc.data.frame"], entry: ENTRY, steps: ["Connect transport", "Subscribe channel", "Receive onFrame callback"], verification: VERIFICATION },
  { id: "chunked-large-publish", title: "Chunked large publish", description: "Publish a 100 KiB payload through automatic chunking.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.chunked-large-publish`, capability: "data-transfer", sdkOperations: ["cc.data.publish.chunk", "cc.data.published"], entry: ENTRY, steps: ["Connect live stream", "Publish 100 KiB payload", "Observe onPublished"], verification: VERIFICATION },
  { id: "stats-pagination", title: "Stats and pagination", description: "Inspect caller-scoped runtime stats and paginated channel lists.", routeId: `${IM_MP_DEMO_ROUTE_NAMESPACE}.stats-pagination`, capability: "data-transfer", sdkOperations: ["data.stats.retrieve", "data.channels.list"], entry: ENTRY, steps: ["Fetch stats", "List channels with page_size", "Inspect cursor pageInfo"], verification: VERIFICATION },
];

export interface ImMpDemoRunInput {
  readonly peer?: string;
  readonly channelId?: string;
  readonly deviceId?: string;
  readonly timeoutMs?: number;
  readonly onFrame?: (event: ImDataFrameEvent) => void;
}

export interface ImMpDataTransferDemoService {
  runFeature(featureId: string, input?: ImMpDemoRunInput): Promise<unknown>;
  disconnect(): void;
}

function resolveTimeoutMs(value: number | undefined): number {
  return typeof value === "number" && Number.isFinite(value) && value > 0
    ? value
    : DEFAULT_WAIT_TIMEOUT_MS;
}

function waitForLiveOpen(
  connection: ImLiveConnection,
  timeoutMs: number,
): Promise<void> {
  return new Promise<void>((resolve, reject) => {
    let settled = false;
    let unsubscribe: (() => void) | null = null;
    const finish = (error?: Error): void => {
      if (settled) {
        return;
      }
      settled = true;
      clearTimeout(timer);
      unsubscribe?.();
      if (error) {
        reject(error);
      } else {
        resolve();
      }
    };
    const timer = setTimeout(() => {
      finish(new Error(`Live data stream did not open within ${timeoutMs}ms.`));
    }, timeoutMs);
    const offState = connection.lifecycle.onStateChange((state: ImLiveConnectionState) => {
      if (state.status === "open") {
        finish();
      } else if (state.status === "error" || state.status === "closed") {
        finish(new Error(`Live data stream closed before opening: ${state.reason ?? state.status}`));
      }
    });
    if (settled) {
      offState();
    } else {
      unsubscribe = offState;
    }
  });
}

export function createImMpDataTransferDemoService(
  resolveClient: () => ImSdkClient,
): ImMpDataTransferDemoService {
  let live: ImLiveConnection | null = null;
  let frameCleanup: (() => void) | null = null;

  const resetLiveListeners = (): void => {
    frameCleanup?.();
    frameCleanup = null;
  };

  const ensureLive = async (
    client: ImSdkClient,
    input: ImMpDemoRunInput,
  ): Promise<ImLiveConnection> => {
    if (live) {
      return live;
    }
    const connection = await client.connect({
      deviceId: input.deviceId ?? DEFAULT_DEVICE_ID,
    });
    live = connection;
    return connection;
  };

  const runFeature = async (
    featureId: string,
    input: ImMpDemoRunInput = {},
  ): Promise<unknown> => {
    const client = resolveClient();
    const peer = input.peer ?? "player-2";
    const existing = input.channelId?.trim();
    const timeoutMs = resolveTimeoutMs(input.timeoutMs);
    switch (featureId) {
      case "channel-direct":
        return client.data.createDirectChannel(peer, {
          deliveryClass: "realtime",
          allowedProtocols: ["udp", "tcp"],
        });
      case "channel-group": {
        const channel = existing
          ? { channelId: existing }
          : await client.data.createGroupChannel("demo-room", {
            deliveryClass: "standard",
            allowedProtocols: ["tcp", "websocket", "udp"],
          });
        const member = await client.data.addMember(channel.channelId, {
          principalId: peer,
          role: "member",
        });
        const members = await client.data.listMembers(channel.channelId, { pageSize: 20 });
        return { channelId: channel.channelId, member, members };
      }
      case "channel-broadcast": {
        const channel = await client.data.createBroadcastChannel("demo-arena", {
          deliveryClass: "realtime",
        });
        const member = await client.data.joinBroadcastChannel(channel.channelId, peer);
        const published = await client.data.publishJson(
          channel.channelId,
          { event: "arena.tick", tick: 1 },
          { deliveryClass: "realtime", protocol: "websocket" },
        );
        return { channel, member, published };
      }
      case "publish-bytes-json": {
        const channelId = existing
          ?? (await client.data.createGroupChannel("demo-room", { deliveryClass: "standard" })).channelId;
        return client.data.publishJson(
          channelId,
          { x: 10, y: 20, tick: Date.now() },
          {
            clientMessageId: `demo-${Date.now()}`,
            deliveryClass: "standard",
            protocol: "tcp",
          },
        );
      }
      case "pull-ack-recovery": {
        const channelId = existing
          ?? (await client.data.createGroupChannel("demo-room", { deliveryClass: "standard" })).channelId;
        const page = await client.data.listMessages(channelId, { pageSize: 20 });
        const ack = await client.data.ack(channelId, page.items.at(-1)?.seq ?? "0");
        return { channelId, page, ack };
      }
      case "live-subscribe-frames": {
        const channelId = existing
          ?? (await client.data.createGroupChannel("demo-room", {
            deliveryClass: "standard",
            allowedProtocols: ["tcp", "websocket", "udp"],
          })).channelId;
        const connection = await ensureLive(client, input);
        await waitForLiveOpen(connection, timeoutMs);
        frameCleanup?.();
        frameCleanup = connection.data.onFrame((event) => {
          input.onFrame?.(event);
        });
        let subscribedChannels: string[] = [];
        const subscribed = await new Promise<string[]>((resolve, reject) => {
          let settled = false;
          let offSubscribed: (() => void) | null = null;
          const finish = (error: Error | null, channels?: string[]): void => {
            if (settled) {
              return;
            }
            settled = true;
            clearTimeout(timer);
            offSubscribed?.();
            if (error) {
              reject(error);
            } else {
              resolve(channels ?? []);
            }
          };
          const timer = setTimeout(() => {
            finish(new Error(`Data subscription acknowledgement timed out after ${timeoutMs}ms.`));
          }, timeoutMs);
          const off = connection.data.onSubscribed((event) => {
            const ids = event.channels.map((channel) => channel.channelId);
            if (ids.includes(channelId)) {
              finish(null, ids);
            }
          });
          if (settled) {
            off();
            return;
          }
          offSubscribed = off;
          connection.data.subscribe([channelId]);
        });
        subscribedChannels = subscribed;
        return {
          channelId,
          deviceId: input.deviceId ?? DEFAULT_DEVICE_ID,
          subscribed: true,
          subscribedChannels,
          awaitingFrame: true,
        };
      }
      case "chunked-large-publish": {
        const channelId = existing
          ?? (await client.data.createGroupChannel("demo-room", { deliveryClass: "standard" })).channelId;
        const connection = await ensureLive(client, input);
        await waitForLiveOpen(connection, timeoutMs);
        let clientMessageId = "";
        const published = await new Promise<ImDataPublishedEvent>((resolve, reject) => {
          let settled = false;
          let offPublished: (() => void) | null = null;
          let offError: (() => void) | null = null;
          const finish = (error: Error | null, event?: ImDataPublishedEvent): void => {
            if (settled) {
              return;
            }
            settled = true;
            clearTimeout(timer);
            offPublished?.();
            offError?.();
            if (error) {
              reject(error);
            } else if (event) {
              resolve(event);
            }
          };
          const timer = setTimeout(() => {
            finish(new Error(`Chunked data publish did not complete within ${timeoutMs}ms.`));
          }, timeoutMs);
          const offErr = connection.data.onError((event) => {
            finish(new Error(`Chunked data publish failed: ${event.code} ${event.message}`));
          });
          const offPublishedEvent = connection.data.onPublished((event) => finish(null, event));
          if (settled) {
            offErr();
            offPublishedEvent();
            return;
          }
          offError = offErr;
          offPublished = offPublishedEvent;
          clientMessageId = connection.data.publish(
            channelId,
            new Uint8Array(CHUNKED_PAYLOAD_BYTES),
            {
              deliveryClass: "standard",
              protocol: "tcp",
              contentType: "application/octet-stream",
            },
          );
        });
        return {
          channelId,
          bytes: CHUNKED_PAYLOAD_BYTES,
          clientMessageId,
          published,
        };
      }
      case "stats-pagination": {
        const stats = await client.data.stats();
        const channels = await client.data.listChannels({ pageSize: 20 });
        return { stats, channels };
      }
      default:
        throw new Error(`Unsupported mini-program demo feature: ${featureId}`);
    }
  };

  const disconnect = (): void => {
    resetLiveListeners();
    if (live) {
      live.disconnect(1000, "mini-program demo finished");
      live = null;
    }
  };

  return { runFeature, disconnect };
}
