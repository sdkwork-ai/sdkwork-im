import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:im_sdk_composed/im_sdk_composed.dart';

String _requireEnv(String name, [String? fallback]) {
  final value = (Platform.environment[name] ?? fallback ?? '').trim();
  if (value.isEmpty) {
    throw StateError('$name is required.');
  }
  return value;
}

String _demoGameKey() {
  final raw = (Platform.environment['IM_GAME_KEY'] ?? 'sdkwork-demo')
      .trim()
      .toLowerCase();
  final normalized = raw
      .replaceAll(RegExp(r'[^a-z0-9._-]+'), '-')
      .replaceFirst(RegExp(r'^[^a-z0-9]+'), '');
  if (normalized.isEmpty) {
    return 'sdkwork-demo';
  }
  return normalized.length > 64 ? normalized.substring(0, 64) : normalized;
}

String _websocketBaseUrl(String httpBaseUrl) {
  final normalized = httpBaseUrl.replaceAll(RegExp(r'/+$'), '');
  if (normalized.endsWith('/im/v3/api')) {
    return normalized.substring(0, normalized.length - '/im/v3/api'.length)
        .replaceFirst(RegExp(r'^http'), 'ws');
  }
  return normalized.replaceFirst(RegExp(r'^http'), 'ws');
}

Map<String, dynamic> _map(Object? value) {
  if (value is Map) {
    return Map<String, dynamic>.from(value);
  }
  return <String, dynamic>{};
}

Map<String, dynamic> _item(Object? responseData) {
  final data = _map(responseData);
  final item = data['item'];
  if (item is Map) {
    return Map<String, dynamic>.from(item);
  }
  return data;
}

String _channelId(Map<String, dynamic> channel) {
  final id = channel['channelId'];
  if (id is String && id.isNotEmpty) {
    return id;
  }
  throw StateError('data channel create response did not include channelId.');
}

class _DemoClient {
  _DemoClient._(this.im, this.composed);

  final SdkworkImClient im;
  final ImSdkComposedClient? composed;

  static _DemoClient create({
    required String baseUrl,
    required String authToken,
    required String accessToken,
  }) {
    final im = SdkworkImClient.withBaseUrl(
      baseUrl: baseUrl,
      authToken: authToken,
      accessToken: accessToken,
    );
    final composed = ImSdkComposedClient(
      transport: im,
      websocketBaseUrl: _websocketBaseUrl(baseUrl),
      accessToken: accessToken,
      authToken: authToken,
    );
    return _DemoClient._(im, composed);
  }

  Future<Map<String, dynamic>> createGameChannel(ImDataGameProfile profile) async {
    final response = await im.data.channelsCreate(
      createImDataGameChannelRequest(profile),
    );
    return _item(response?.data);
  }

  Future<void> addMember(String channelId, String principalId, String role) async {
    await im.data.channelsMembersCreate(
      channelId,
      AddDataMemberRequest(principalId: principalId, role: role),
    );
  }

  Future<Map<String, dynamic>> publishGameJson(
    String channelId,
    ImDataGameProfile profile,
    Object payload, {
    required String protocol,
    String? clientMessageId,
  }) async {
    final envelope = createImGameDataEnvelope(profile, payload);
    final response = await im.data.channelsMessagesCreate(
      channelId,
      PublishDataMessageRequest(
        clientMessageId: clientMessageId,
        deliveryClass: profile.deliveryClass,
        protocol: protocol,
        contentType: 'application/json',
        payload: base64Encode(utf8.encode(jsonEncode(envelope.toJson()))),
      ),
    );
    return _item(response?.data);
  }

  Future<List<Map<String, dynamic>>> pullAndVerify(String channelId) async {
    final response = await im.data.channelsMessagesList(channelId, 20);
    final data = _map(response?.data);
    final rawItems = data['items'];
    if (rawItems is! List || rawItems.isEmpty) {
      throw StateError('channel $channelId has no retained messages to verify.');
    }
    final items = rawItems
        .whereType<Map>()
        .map((item) => Map<String, dynamic>.from(item))
        .toList(growable: false);
    for (final message in items) {
      final rawPayload = message['payload'];
      final decoded = rawPayload is String ? base64Decode(rawPayload) : const <int>[];
      final envelope = parseImGameDataEnvelope(utf8.decode(decoded));
      stdout.writeln(
        '  pulled seq=${message['seq']} schema=${envelope.schema} '
        'v${envelope.schemaVersion} game=${envelope.gameKey}',
      );
    }
    final latestSeq = items.last['seq'].toString();
    await im.data.channelsAck(
      channelId,
      AckDataMessagesRequest(ackedSeq: latestSeq),
    );
    return items;
  }

  Future<void> deleteChannel(String channelId) async {
    try {
      await im.data.channelsDelete(channelId);
    } catch (error) {
      stderr.writeln('  cleanup failed for $channelId: $error');
    }
  }
}

ImDataGameProfile _profile(
  String gameKey,
  String suffix,
  ImDataGameScenario scenario,
  String schema, {
  String? name,
  String? mode,
  String? directPeerPrincipalId,
  List<String>? allowedProtocols,
  int? maxMembers,
  String? maxPayloadBytes,
  int? maxRetainedMessages,
  String? ttlMs,
  Map<String, String>? metadata,
}) {
  return ImDataGameProfile(
    gameKey: gameKey,
    scenario: scenario,
    schema: schema,
    name: name ?? '$gameKey-${scenario.wireName}-$suffix',
    mode: mode,
    directPeerPrincipalId: directPeerPrincipalId,
    allowedProtocols: allowedProtocols,
    maxMembers: maxMembers,
    maxPayloadBytes: maxPayloadBytes,
    maxRetainedMessages: maxRetainedMessages,
    ttlMs: ttlMs,
    metadata: metadata,
  );
}

Future<void> _runScenario(
  _DemoClient client,
  ImDataGameProfile profile,
  Object payload,
  String peerId,
  String protocol,
) async {
  stdout.writeln('\nScenario ${profile.scenario.wireName} (${profile.schema})');
  final channel = await client.createGameChannel(profile);
  final channelId = _channelId(channel);
  try {
    if (profile.scenario == ImDataGameScenario.broadcastAnnouncement) {
      await client.addMember(channelId, peerId, 'subscriber');
    } else if (profile.mode != 'direct') {
      await client.addMember(channelId, peerId, 'member');
    }
    final published = await client.publishGameJson(
      channelId,
      profile,
      payload,
      protocol: protocol,
      clientMessageId:
          '${profile.scenario.wireName}-${DateTime.now().millisecondsSinceEpoch}',
    );
    final message = _map(published['message']);
    stdout.writeln(
      '  published seq=${message['seq']} bytes=${message['payloadBytes']} '
      'contentType=${message['contentType']}',
    );
    await client.pullAndVerify(channelId);
  } finally {
    await client.deleteChannel(channelId);
  }
}

Future<void> _runLiveScenario(
  _DemoClient client,
  String gameKey,
  String suffix,
  String peerId,
) async {
  stdout.writeln('\nLive stream scenario (WebSocket CCP)');
  final composed = client.composed;
  if (composed == null) {
    throw StateError('composed client is required for live data.');
  }
  final profile = _profile(
    gameKey,
    suffix,
    ImDataGameScenario.reliableEvent,
    'game.demo.live-event.v1',
    name: '$gameKey-live-$suffix',
    maxMembers: 8,
    maxPayloadBytes: '262144',
    maxRetainedMessages: 64,
  );
  final channel = await client.createGameChannel(profile);
  final channelId = _channelId(channel);
  ImLiveConnection? live;
  void Function()? offFrame;
  void Function()? offError;
  void Function()? offSubscribed;
  try {
    await client.addMember(channelId, peerId, 'member');
    live = await composed.connect(
      options: const ImConnectOptions(),
    );
    final subscribed = Completer<void>();
    final received = Completer<void>();
    final timer = Timer(const Duration(seconds: 12), () {
      if (!subscribed.isCompleted) {
        subscribed.completeError(StateError('timed out waiting for data.subscribed'));
      }
      if (!received.isCompleted) {
        received.completeError(StateError('timed out waiting for data.frame'));
      }
    });
    try {
      offSubscribed = live.data.onSubscribed((event) {
        if (event.channels.any((item) => item.channelId == channelId) &&
            !subscribed.isCompleted) {
          subscribed.complete();
        }
      });
      offError = live.data.onError((event) {
        final error = StateError('live data error: ${event.code} ${event.message}');
        if (!subscribed.isCompleted) {
          subscribed.completeError(error);
        }
        if (!received.isCompleted) {
          received.completeError(error);
        }
      });
      offFrame = live.data.onFrame((event) {
        if (event.channelId != channelId) {
          return;
        }
        final envelope = parseImGameDataEnvelope(
          utf8.decode(base64Decode(event.message.payload)),
        );
        stdout.writeln(
          '  live frame seq=${event.message.seq} schema=${envelope.schema} '
          'payload=${jsonEncode(envelope.payload)}',
        );
        if (!received.isCompleted) {
          received.complete();
        }
      });
      live.data.subscribe(<String>[channelId]);
      await subscribed.future;
      live.data.publishJson(
        channelId,
        createImGameDataEnvelope(profile, <String, dynamic>{
          'tick': 7,
          'action': 'live-move',
        }).toJson(),
        ImDataPublishOptions(
          clientMessageId: 'live-${DateTime.now().millisecondsSinceEpoch}',
          deliveryClass: 'standard',
          protocol: 'websocket',
        ),
      );
      await received.future;
      await client.pullAndVerify(channelId);
    } finally {
      timer.cancel();
    }
  } finally {
    offFrame?.call();
    offError?.call();
    offSubscribed?.call();
    live?.disconnect();
    await client.deleteChannel(channelId);
  }
}

Future<void> main() async {
  final baseUrl = _requireEnv('IM_BASE_URL', 'http://127.0.0.1:28080');
  final authToken = _requireEnv('IM_AUTH_TOKEN');
  final accessToken = _requireEnv('IM_ACCESS_TOKEN');
  final peerId = _requireEnv('IM_DEMO_PEER_ID', '2');
  final gameKey = _demoGameKey();
  final suffix = DateTime.now().millisecondsSinceEpoch.toRadixString(36);
  final client = _DemoClient.create(
    baseUrl: baseUrl,
    authToken: authToken,
    accessToken: accessToken,
  );

  stdout.writeln('IM data transfer game demo base=$baseUrl game=$gameKey');

  await _runScenario(
    client,
    _profile(
      gameKey,
      suffix,
      ImDataGameScenario.realtimeState,
      'game.demo.direct-state.v1',
      mode: 'direct',
      directPeerPrincipalId: peerId,
      allowedProtocols: const <String>['udp', 'tcp'],
      ttlMs: '15000',
    ),
    <String, dynamic>{'x': 10, 'y': 20, 'tick': 1},
    peerId,
    'udp',
  );

  await _runScenario(
    client,
    _profile(
      gameKey,
      suffix,
      ImDataGameScenario.reliableEvent,
      'game.demo.match-event.v1',
      mode: 'group',
      allowedProtocols: const <String>['tcp', 'websocket', 'http'],
      maxMembers: 8,
      maxRetainedMessages: 128,
      metadata: const <String, String>{'demo.owner': 'flutter-sdk'},
    ),
    <String, dynamic>{'action': 'move', 'from': 'e2', 'to': 'e4', 'seq': 1},
    peerId,
    'tcp',
  );

  await _runScenario(
    client,
    _profile(
      gameKey,
      suffix,
      ImDataGameScenario.bulkSnapshot,
      'game.demo.replay-snapshot.v1',
      mode: 'group',
      allowedProtocols: const <String>['tcp', 'websocket', 'http'],
      maxPayloadBytes: '1048576',
      maxRetainedMessages: 16,
      metadata: const <String, String>{'demo.compression': 'none'},
    ),
    <String, dynamic>{
      'room': 'demo-room',
      'tick': 120,
      'entities': List<Map<String, dynamic>>.generate(
        256,
        (index) => <String, dynamic>{
          'id': 'e-$index',
          'x': index % 32,
          'y': index ~/ 32,
        },
      ),
    },
    peerId,
    'tcp',
  );

  await _runScenario(
    client,
    _profile(
      gameKey,
      suffix,
      ImDataGameScenario.broadcastAnnouncement,
      'game.demo.arena-notice.v1',
      mode: 'broadcast',
      allowedProtocols: const <String>['tcp', 'websocket'],
      maxMembers: 1024,
      metadata: const <String, String>{'demo.channel': 'arena'},
    ),
    <String, dynamic>{'event': 'season-start', 'season': 3},
    peerId,
    'websocket',
  );

  if ((Platform.environment['IM_ENABLE_LIVE'] ?? '0') == '1') {
    await _runLiveScenario(client, gameKey, suffix, peerId);
  } else {
    stdout.writeln(
      '\nSkipping live WebSocket scenario (set IM_ENABLE_LIVE=1 to enable).',
    );
  }

  stdout.writeln('\nIM data transfer game demo completed.');
}
