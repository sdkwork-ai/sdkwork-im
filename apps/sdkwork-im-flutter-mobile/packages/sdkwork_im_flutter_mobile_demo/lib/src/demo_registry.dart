class ImFlutterDemoFeature {
  const ImFlutterDemoFeature({
    required this.id,
    required this.title,
    required this.description,
    required this.routeId,
    required this.capability,
    required this.sdkOperations,
    required this.entry,
    required this.steps,
    required this.verification,
  });

  final String id;
  final String title;
  final String description;
  final String routeId;
  final String capability;
  final List<String> sdkOperations;
  final String entry;
  final List<String> steps;
  final String verification;
}

const String imFlutterDemoRouteNamespace = 'app.demo.im-flutter';
const String _entry = 'lib/sdkwork_im_flutter_mobile_demo.dart';
const String _verification = '(cd apps/sdkwork-im-flutter-mobile/packages/sdkwork_im_flutter_mobile_demo && flutter test) && node scripts/dev/sdkwork-im-app-demos.test.mjs';

const List<ImFlutterDemoFeature> imFlutterDemoFeatures = <ImFlutterDemoFeature>[
  ImFlutterDemoFeature(id: 'channel-direct', title: 'Direct channel (1:1)', description: 'Create or reuse a direct channel scoped to both principals.', routeId: '$imFlutterDemoRouteNamespace.channel-direct', capability: 'data-transfer', sdkOperations: <String>['data.channels.create', 'data.channels.retrieve'], entry: _entry, steps: <String>['Enter peer principal', 'Create direct channel', 'Publish realtime state', 'Verify response'], verification: _verification),
  ImFlutterDemoFeature(id: 'channel-group', title: 'Group channel', description: 'Create a group channel and add/remove members.', routeId: '$imFlutterDemoRouteNamespace.channel-group', capability: 'data-transfer', sdkOperations: <String>['data.channels.create', 'data.channels.members.create', 'data.channels.members.list'], entry: _entry, steps: <String>['Create group channel', 'Add member', 'List members'], verification: _verification),
  ImFlutterDemoFeature(id: 'channel-broadcast', title: 'Broadcast channel', description: 'Owner publishes announcements to subscribers who self-join.', routeId: '$imFlutterDemoRouteNamespace.channel-broadcast', capability: 'data-transfer', sdkOperations: <String>['data.channels.create', 'data.channels.members.create', 'data.channels.messages.create'], entry: _entry, steps: <String>['Create broadcast channel', 'Join as subscriber', 'Publish broadcast'], verification: _verification),
  ImFlutterDemoFeature(id: 'publish-bytes-json', title: 'Publish bytes and JSON', description: 'Publish binary or JSON payloads with tier and protocol hints.', routeId: '$imFlutterDemoRouteNamespace.publish-bytes-json', capability: 'data-transfer', sdkOperations: <String>['data.channels.messages.create'], entry: _entry, steps: <String>['Select channel', 'Publish JSON snapshot', 'Inspect published result'], verification: _verification),
  ImFlutterDemoFeature(id: 'pull-ack-recovery', title: 'Pull and ACK recovery', description: 'Pull retained messages with cursor pagination and acknowledge a sequence.', routeId: '$imFlutterDemoRouteNamespace.pull-ack-recovery', capability: 'data-transfer', sdkOperations: <String>['data.channels.messages.list', 'data.channels.ack'], entry: _entry, steps: <String>['Pull page', 'Inspect pageInfo', 'ACK last sequence'], verification: _verification),
  ImFlutterDemoFeature(id: 'live-subscribe-frames', title: 'Live subscribe and frames', description: 'Connect the live CCP data stream and subscribe to channel pushes.', routeId: '$imFlutterDemoRouteNamespace.live-subscribe-frames', capability: 'data-transfer', sdkOperations: <String>['cc.data.subscribe', 'cc.data.frame'], entry: _entry, steps: <String>['Connect transport', 'Subscribe channel', 'Receive onFrame callback'], verification: _verification),
  ImFlutterDemoFeature(id: 'chunked-large-publish', title: 'Chunked large publish', description: 'Publish a 100 KiB payload through automatic chunking.', routeId: '$imFlutterDemoRouteNamespace.chunked-large-publish', capability: 'data-transfer', sdkOperations: <String>['cc.data.publish.chunk', 'cc.data.published'], entry: _entry, steps: <String>['Connect live stream', 'Publish 100 KiB payload', 'Observe onPublished'], verification: _verification),
  ImFlutterDemoFeature(id: 'stats-pagination', title: 'Stats and pagination', description: 'Inspect caller-scoped runtime stats and paginated channel lists.', routeId: '$imFlutterDemoRouteNamespace.stats-pagination', capability: 'data-transfer', sdkOperations: <String>['data.stats.retrieve', 'data.channels.list'], entry: _entry, steps: <String>['Fetch stats', 'List channels with page_size', 'Inspect cursor pageInfo'], verification: _verification),
];
