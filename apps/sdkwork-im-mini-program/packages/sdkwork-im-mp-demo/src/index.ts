import type { ImSdkClient } from "@sdkwork/im-mp-core/sdk";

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
const VERIFICATION = "node scripts/dev/sdkwork-im-app-demos.test.mjs";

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

export interface ImMpDataTransferDemoService {
  runFeature(featureId: string, input?: { peer?: string; channelId?: string }): Promise<unknown>;
}

export function createImMpDataTransferDemoService(resolveClient: () => ImSdkClient): ImMpDataTransferDemoService {
  return {
    async runFeature(featureId, input = {}) {
      const client = resolveClient();
      const peer = input.peer ?? "player-2";
      const existing = input.channelId?.trim();
      switch (featureId) {
        case "channel-direct":
          return client.data.createDirectChannel(peer, { deliveryClass: "realtime", allowedProtocols: ["udp", "tcp"] });
        case "channel-group": {
          const channel = existing ? { channelId: existing } : await client.data.createGroupChannel("demo-room", { deliveryClass: "standard", allowedProtocols: ["tcp", "websocket", "udp"] });
          await client.data.addMember(channel.channelId, { principalId: peer, role: "member" });
          return client.data.listMembers(channel.channelId, { pageSize: 20 });
        }
        case "channel-broadcast": {
          const channel = await client.data.createBroadcastChannel("demo-arena", { deliveryClass: "realtime" });
          await client.data.joinBroadcastChannel(channel.channelId, peer);
          return client.data.publishJson(channel.channelId, { event: "arena.tick" }, { deliveryClass: "realtime", protocol: "websocket" });
        }
        case "publish-bytes-json": {
          const channelId = existing ?? (await client.data.createGroupChannel("demo-room", { deliveryClass: "standard" })).channelId;
          return client.data.publishJson(channelId, { x: 10, y: 20 }, { clientMessageId: `demo-${Date.now()}`, deliveryClass: "standard", protocol: "tcp" });
        }
        case "pull-ack-recovery": {
          const channelId = existing ?? (await client.data.createGroupChannel("demo-room", { deliveryClass: "standard" })).channelId;
          const page = await client.data.listMessages(channelId, { pageSize: 20 });
          const ack = await client.data.ack(channelId, page.items.at(-1)?.seq ?? "0");
          return { page, ack };
        }
        case "stats-pagination": {
          const stats = await client.data.stats();
          const channels = await client.data.listChannels({ pageSize: 20 });
          return { stats, channels };
        }
        default:
          throw new Error(`Unsupported mini-program demo feature: ${featureId}`);
      }
    },
  };
}
