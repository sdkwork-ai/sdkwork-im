export interface ImDemoFeature {
  readonly id: string;
  readonly title: string;
  readonly description: string;
  readonly routeId: string;
  readonly capability: string;
  readonly sdkOperations: readonly string[];
  readonly steps: readonly string[];
}

export const IM_H5_DEMO_ROUTE_NAMESPACE = "app.demo.im-h5";

export const imH5DemoFeatures: readonly ImDemoFeature[] = [
  {
    id: "channel-direct",
    title: "Direct channel (1:1)",
    description: "Create or reuse a direct channel scoped to both principals.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.channel-direct`,
    capability: "data-transfer",
    sdkOperations: ["data.channels.create", "data.channels.retrieve"],
    steps: ["Enter peer principal", "Create direct channel", "Publish realtime state", "Verify response"],
  },
  {
    id: "channel-group",
    title: "Group channel",
    description: "Create a group channel and add/remove members.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.channel-group`,
    capability: "data-transfer",
    sdkOperations: ["data.channels.create", "data.channels.members.create", "data.channels.members.list"],
    steps: ["Create group channel", "Add member", "List members"],
  },
  {
    id: "channel-broadcast",
    title: "Broadcast channel",
    description: "Owner publishes announcements to subscribers who self-join.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.channel-broadcast`,
    capability: "data-transfer",
    sdkOperations: ["data.channels.create", "data.channels.members.create", "data.channels.messages.create"],
    steps: ["Create broadcast channel", "Join as subscriber", "Publish broadcast"],
  },
  {
    id: "publish-bytes-json",
    title: "Publish bytes and JSON",
    description: "Publish binary or JSON payloads with tier and protocol hints.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.publish-bytes-json`,
    capability: "data-transfer",
    sdkOperations: ["data.channels.messages.create"],
    steps: ["Select channel", "Publish JSON snapshot", "Inspect published result"],
  },
  {
    id: "pull-ack-recovery",
    title: "Pull and ACK recovery",
    description: "Pull retained messages with cursor pagination and acknowledge a sequence.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.pull-ack-recovery`,
    capability: "data-transfer",
    sdkOperations: ["data.channels.messages.list", "data.channels.ack"],
    steps: ["Pull page", "Inspect pageInfo", "ACK last sequence"],
  },
  {
    id: "live-subscribe-frames",
    title: "Live subscribe and frames",
    description: "Connect the live CCP data stream and subscribe to channel pushes.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.live-subscribe-frames`,
    capability: "data-transfer",
    sdkOperations: ["cc.data.subscribe", "cc.data.frame"],
    steps: ["Connect WebSocket", "Subscribe channel", "Receive onFrame callback"],
  },
  {
    id: "chunked-large-publish",
    title: "Chunked large publish",
    description: "Publish a 100 KiB payload through automatic chunking.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.chunked-large-publish`,
    capability: "data-transfer",
    sdkOperations: ["cc.data.publish.chunk", "cc.data.published"],
    steps: ["Connect live stream", "Publish 100 KiB payload", "Observe onPublished"],
  },
  {
    id: "stats-pagination",
    title: "Stats and pagination",
    description: "Inspect caller-scoped runtime stats and paginated channel lists.",
    routeId: `${IM_H5_DEMO_ROUTE_NAMESPACE}.stats-pagination`,
    capability: "data-transfer",
    sdkOperations: ["data.stats.retrieve", "data.channels.list"],
    steps: ["Fetch stats", "List channels with page_size", "Inspect cursor pageInfo"],
  },
];
