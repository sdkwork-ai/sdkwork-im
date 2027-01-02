/**
 * SDKWork IM HarmonyOS mobile independent demo package public boundary.
 *
 * Authority: APP_DEMO_SPEC.md, HARMONY_APP_MOBILE_ARCHITECTURE_SPEC.md.
 * Demo features consume injected SDK ports through the shell/bootstrap; this
 * package never constructs SDK clients or raw HTTP.
 */
export interface ImHarmonyDemoFeature {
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

export const IM_HARMONY_DEMO_ROUTE_NAMESPACE: string = 'app.demo.im-harmony';
const DEMO_ENTRY: string = 'src/main/ets/Index.ets';
const DEMO_VERIFICATION: string = 'node scripts/dev/sdkwork-im-app-demos.test.mjs';

export const IM_HARMONY_DEMO_FEATURES: readonly ImHarmonyDemoFeature[] = [
  { id: 'channel-direct', title: 'Direct channel (1:1)', description: 'Create or reuse a direct channel scoped to both principals.', routeId: 'app.demo.im-harmony.channel-direct', capability: 'data-transfer', sdkOperations: ['data.channels.create', 'data.channels.retrieve'], entry: DEMO_ENTRY, steps: ['Enter peer principal', 'Create direct channel', 'Publish realtime state', 'Verify response'], verification: DEMO_VERIFICATION },
  { id: 'channel-group', title: 'Group channel', description: 'Create a group channel and add/remove members.', routeId: 'app.demo.im-harmony.channel-group', capability: 'data-transfer', sdkOperations: ['data.channels.create', 'data.channels.members.create', 'data.channels.members.list'], entry: DEMO_ENTRY, steps: ['Create group channel', 'Add member', 'List members'], verification: DEMO_VERIFICATION },
  { id: 'channel-broadcast', title: 'Broadcast channel', description: 'Owner publishes announcements to subscribers who self-join.', routeId: 'app.demo.im-harmony.channel-broadcast', capability: 'data-transfer', sdkOperations: ['data.channels.create', 'data.channels.members.create', 'data.channels.messages.create'], entry: DEMO_ENTRY, steps: ['Create broadcast channel', 'Join as subscriber', 'Publish broadcast'], verification: DEMO_VERIFICATION },
  { id: 'publish-bytes-json', title: 'Publish bytes and JSON', description: 'Publish binary or JSON payloads with tier and protocol hints.', routeId: 'app.demo.im-harmony.publish-bytes-json', capability: 'data-transfer', sdkOperations: ['data.channels.messages.create'], entry: DEMO_ENTRY, steps: ['Select channel', 'Publish JSON snapshot', 'Inspect published result'], verification: DEMO_VERIFICATION },
  { id: 'pull-ack-recovery', title: 'Pull and ACK recovery', description: 'Pull retained messages with cursor pagination and acknowledge a sequence.', routeId: 'app.demo.im-harmony.pull-ack-recovery', capability: 'data-transfer', sdkOperations: ['data.channels.messages.list', 'data.channels.ack'], entry: DEMO_ENTRY, steps: ['Pull page', 'Inspect pageInfo', 'ACK last sequence'], verification: DEMO_VERIFICATION },
  { id: 'live-subscribe-frames', title: 'Live subscribe and frames', description: 'Connect the live CCP data stream and subscribe to channel pushes.', routeId: 'app.demo.im-harmony.live-subscribe-frames', capability: 'data-transfer', sdkOperations: ['cc.data.subscribe', 'cc.data.frame'], entry: DEMO_ENTRY, steps: ['Connect transport', 'Subscribe channel', 'Receive onFrame callback'], verification: DEMO_VERIFICATION },
  { id: 'chunked-large-publish', title: 'Chunked large publish', description: 'Publish a 100 KiB payload through automatic chunking.', routeId: 'app.demo.im-harmony.chunked-large-publish', capability: 'data-transfer', sdkOperations: ['cc.data.publish.chunk', 'cc.data.published'], entry: DEMO_ENTRY, steps: ['Connect live stream', 'Publish 100 KiB payload', 'Observe onPublished'], verification: DEMO_VERIFICATION },
  { id: 'stats-pagination', title: 'Stats and pagination', description: 'Inspect caller-scoped runtime stats and paginated channel lists.', routeId: 'app.demo.im-harmony.stats-pagination', capability: 'data-transfer', sdkOperations: ['data.stats.retrieve', 'data.channels.list'], entry: DEMO_ENTRY, steps: ['Fetch stats', 'List channels with page_size', 'Inspect cursor pageInfo'], verification: DEMO_VERIFICATION },
];

export { ImHarmonyDataTransferDemoPage } from './pages/DataTransferDemoPage';
