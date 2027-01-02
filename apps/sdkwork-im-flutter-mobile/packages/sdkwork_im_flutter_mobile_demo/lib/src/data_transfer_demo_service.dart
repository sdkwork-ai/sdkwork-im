import 'dart:async';
import 'dart:convert';

import 'package:sdkwork_im_flutter_mobile_core/sdkwork_im_flutter_mobile_core.dart';

const int _chunkedPayloadBytes = 100 * 1024;
const Duration _defaultTimeout = Duration(seconds: 15);
const String _defaultDeviceId = 'flutter-demo-device';
const String _demoGameKey = 'sdkwork-im-demo';

ImDataGameProfile _directDemoProfile(String peer) {
  return ImDataGameProfile(
    gameKey: _demoGameKey,
    scenario: ImDataGameScenario.realtimeState,
    schema: 'sdkwork.im.demo.direct-state.v1',
    name: 'demo-direct',
    mode: 'direct',
    directPeerPrincipalId: peer,
    deliveryClass: 'realtime',
    allowedProtocols: const <String>['udp', 'tcp'],
  );
}

ImDataGameProfile _groupDemoProfile() {
  return const ImDataGameProfile(
    gameKey: _demoGameKey,
    scenario: ImDataGameScenario.reliableEvent,
    schema: 'sdkwork.im.demo.event.v1',
    name: 'demo-room',
    mode: 'group',
    deliveryClass: 'standard',
    allowedProtocols: <String>['tcp', 'websocket', 'udp'],
    maxMembers: 16,
    maxPayloadBytes: '1048576',
    maxRetainedMessages: 256,
    metadata: <String, String>{'sdkwork.demo.owner': 'im-flutter-mobile'},
  );
}

ImDataGameProfile _broadcastDemoProfile() {
  return const ImDataGameProfile(
    gameKey: _demoGameKey,
    scenario: ImDataGameScenario.broadcastAnnouncement,
    schema: 'sdkwork.im.demo.announcement.v1',
    name: 'demo-arena',
    mode: 'broadcast',
    deliveryClass: 'standard',
    allowedProtocols: <String>['tcp', 'websocket'],
    maxMembers: 1024,
    maxRetainedMessages: 512,
    metadata: <String, String>{'sdkwork.demo.owner': 'im-flutter-mobile'},
  );
}

typedef ImFlutterLiveConnector = Future<ImLiveConnection> Function(
  ImSdkClientBundle bundle,
  String deviceId,
);

/// Runs each Flutter data-transfer demo feature through the injected IM SDK
/// composition boundary. No transport, raw HTTP, or credential header assembly
/// lives in this package.
class ImFlutterDataTransferDemoService {
  ImFlutterDataTransferDemoService({
    required ImSdkClientBundle Function() resolveClient,
    ImFlutterLiveConnector? connectLive,
  })  : _resolveClient = resolveClient,
        _connectLive = connectLive;

  final ImSdkClientBundle Function() _resolveClient;
  final ImFlutterLiveConnector? _connectLive;

  ImLiveConnection? _live;
  void Function()? _frameUnsubscribe;
  ImDataFrameEvent? lastFrame;

  Future<Map<String, dynamic>> runFeature(
    String featureId, {
    String peer = 'player-2',
    String? channelId,
    String deviceId = _defaultDeviceId,
    Duration timeout = _defaultTimeout,
    void Function(ImDataFrameEvent event)? onFrame,
  }) async {
    final bundle = _resolveClient();
    final existing = channelId?.trim();
    switch (featureId) {
      case 'channel-direct':
        return _item(await _createChannelFromProfile(
          bundle,
          _directDemoProfile(peer),
        ));
      case 'channel-group':
        final id = await _ensureGroupChannel(bundle, existing);
        final member = _item(await _addMember(bundle, id, peer, 'member'));
        final members = _map((await bundle.imSdk.data
                .channelsMembersList(id, 20))
            ?.data);
        return <String, dynamic>{
          'channelId': id,
          'member': member,
          'members': members,
        };
      case 'channel-broadcast':
        final channel = _item(await _createChannelFromProfile(
          bundle,
          _broadcastDemoProfile(),
        ));
        final id = _channelId(channel);
        final member = _item(await _addMember(bundle, id, peer, 'subscriber'));
        final published = _item(await _publishGameJson(
          bundle,
          id,
          _broadcastDemoProfile(),
          <String, dynamic>{'event': 'arena.tick', 'tick': 1},
          deliveryClass: 'standard',
          protocol: 'websocket',
        ));
        return <String, dynamic>{
          'channel': channel,
          'member': member,
          'published': published,
        };
      case 'publish-bytes-json':
        final id = await _ensureGroupChannel(bundle, existing);
        final published = _item(await _publishGameJson(
          bundle,
          id,
          _groupDemoProfile(),
          <String, dynamic>{
            'x': 10,
            'y': 20,
            'tick': DateTime.now().millisecondsSinceEpoch,
          },
          deliveryClass: 'standard',
          protocol: 'tcp',
          clientMessageId: 'demo-${DateTime.now().millisecondsSinceEpoch}',
        ));
        return <String, dynamic>{'channelId': id, 'published': published};
      case 'pull-ack-recovery':
        final id = await _ensureGroupChannel(bundle, existing);
        final page = _map((await bundle.imSdk.data
                .channelsMessagesList(id, 20))
            ?.data);
        final items = page['items'];
        var lastSeq = '0';
        if (items is List && items.isNotEmpty) {
          final last = items.last;
          if (last is Map) {
            lastSeq = _string(last['seq']) ?? '0';
          }
        }
        final ackResponse =
            await bundle.imSdk.data.channelsAck(id, AckDataMessagesRequest(ackedSeq: lastSeq));
        return <String, dynamic>{
          'channelId': id,
          'page': page,
          'ack': _item(ackResponse?.data),
        };
      case 'live-subscribe-frames':
        final id = await _ensureGroupChannel(bundle, existing);
        final connection = await _ensureLive(bundle, deviceId);
        await _waitForOpen(connection, timeout);
        _frameUnsubscribe?.call();
        _frameUnsubscribe = connection.data.onFrame((event) {
          lastFrame = event;
          onFrame?.call(event);
        });
        final subscribedChannels = await _waitForSubscribed(connection, id, timeout);
        return <String, dynamic>{
          'channelId': id,
          'deviceId': deviceId,
          'subscribed': true,
          'subscribedChannels': subscribedChannels,
          'awaitingFrame': true,
        };
      case 'chunked-large-publish':
        final id = await _ensureGroupChannel(bundle, existing);
        final connection = await _ensureLive(bundle, deviceId);
        await _waitForOpen(connection, timeout);
        var settled = false;
        void Function()? offPublished;
        void Function()? offError;
        Timer? timer;
        final completer = Completer<ImDataPublishedEvent>();
        void finish(ImDataPublishedEvent? event, [Object? error]) {
          if (settled) {
            return;
          }
          settled = true;
          timer?.cancel();
          offPublished?.call();
          offError?.call();
          if (error != null) {
            completer.completeError(error);
          } else if (event != null) {
            completer.complete(event);
          }
        }

        timer = Timer(timeout, () {
          finish(null, StateError('Chunked data publish did not complete within ${timeout.inMilliseconds}ms.'));
        });
        final registeredPublished = connection.data.onPublished((event) => finish(event));
        final registeredError = connection.data.onError((event) {
          finish(null, StateError('Chunked data publish failed: ${event.code} ${event.message}'));
        });
        offPublished = registeredPublished;
        offError = registeredError;
        final clientMessageId = connection.data.publish(
          id,
          List<int>.generate(_chunkedPayloadBytes, (index) => index % 251),
          const ImDataPublishOptions(
            deliveryClass: 'standard',
            protocol: 'tcp',
            contentType: 'application/octet-stream',
          ),
        );
        final published = await completer.future;
        return <String, dynamic>{
          'channelId': id,
          'bytes': _chunkedPayloadBytes,
          'clientMessageId': clientMessageId,
          'published': <String, dynamic>{
            'duplicate': published.duplicate,
            'deliveredLinks': published.deliveredLinks,
            'droppedLinks': published.droppedLinks,
            'payloadOmitted': published.payloadOmitted,
            'messageId': published.message.messageId,
            'seq': published.message.seq,
            'payloadBytes': published.message.payloadBytes,
          },
        };
      case 'stats-pagination':
        final statsResponse = await bundle.imSdk.data.statsRetrieve();
        final channelsResponse = await bundle.imSdk.data.channelsList(20);
        return <String, dynamic>{
          'stats': _item(statsResponse?.data),
          'channels': _map(channelsResponse?.data),
        };
      default:
        throw ArgumentError.value(featureId, 'featureId', 'Unsupported Flutter demo feature');
    }
  }

  void disconnect() {
    _frameUnsubscribe?.call();
    _frameUnsubscribe = null;
    _live?.disconnect(1000, 'flutter demo finished');
    _live = null;
  }

  Future<ImLiveConnection> _ensureLive(ImSdkClientBundle bundle, String deviceId) async {
    final existing = _live;
    if (existing != null) {
      return existing;
    }
    final connector = _connectLive;
    final connection = connector != null
        ? await connector(bundle, deviceId)
        : await bundle.composed.connect(options: ImConnectOptions(deviceId: deviceId));
    _live = connection;
    return connection;
  }

  Future<String> _ensureGroupChannel(ImSdkClientBundle bundle, String? existing) async {
    if (existing != null && existing.isNotEmpty) {
      return existing;
    }
    final channel = _item(await _createChannelFromProfile(
      bundle,
      _groupDemoProfile(),
    ));
    return _channelId(channel);
  }

  Future<Object?> _createChannelFromProfile(
    ImSdkClientBundle bundle,
    ImDataGameProfile profile,
  ) async {
    final response = await bundle.imSdk.data.channelsCreate(
      createImDataGameChannelRequest(profile),
    );
    return response?.data;
  }

  Future<Object?> _addMember(
    ImSdkClientBundle bundle,
    String channelId,
    String principalId,
    String role,
  ) async {
    final response = await bundle.imSdk.data.channelsMembersCreate(
      channelId,
      AddDataMemberRequest(principalId: principalId, role: role),
    );
    return response?.data;
  }

  Future<Object?> _publishGameJson(
    ImSdkClientBundle bundle,
    String channelId,
    ImDataGameProfile profile,
    Object value, {
    String? deliveryClass,
    String? protocol,
    String? clientMessageId,
  }) async {
    final envelope = createImGameDataEnvelope(profile, value);
    final response = await bundle.imSdk.data.channelsMessagesCreate(
      channelId,
      PublishDataMessageRequest(
        clientMessageId: clientMessageId,
        deliveryClass: deliveryClass,
        protocol: protocol,
        contentType: 'application/json',
        payload: base64Encode(utf8.encode(jsonEncode(envelope.toJson()))),
      ),
    );
    return response?.data;
  }

  Future<void> _waitForOpen(ImLiveConnection connection, Duration timeout) {
    final completer = Completer<void>();
    var settled = false;
    void Function()? unsubscribe;
    Timer? timer;
    void finish([Object? error]) {
      if (settled) {
        return;
      }
      settled = true;
      timer?.cancel();
      unsubscribe?.call();
      if (error != null) {
        completer.completeError(error);
      } else {
        completer.complete();
      }
    }

    timer = Timer(timeout, () {
      finish(StateError('Live data stream did not open within ${timeout.inMilliseconds}ms.'));
    });
    final off = connection.lifecycle.onStateChange((state) {
      if (state.status == 'open') {
        finish();
      } else if (state.status == 'error' || state.status == 'closed') {
        finish(StateError('Live data stream closed before opening: ${state.reason ?? state.status}'));
      }
    });
    if (settled) {
      off();
    } else {
      unsubscribe = off;
    }
    return completer.future;
  }

  Future<List<String>> _waitForSubscribed(
    ImLiveConnection connection,
    String channelId,
    Duration timeout,
  ) {
    final completer = Completer<List<String>>();
    var settled = false;
    void Function()? unsubscribe;
    Timer? timer;
    void finish(List<String>? channels, [Object? error]) {
      if (settled) {
        return;
      }
      settled = true;
      timer?.cancel();
      unsubscribe?.call();
      if (error != null) {
        completer.completeError(error);
      } else {
        completer.complete(channels ?? const <String>[]);
      }
    }

    timer = Timer(timeout, () {
      finish(null, StateError('Data subscription acknowledgement timed out after ${timeout.inMilliseconds}ms.'));
    });
    final off = connection.data.onSubscribed((event) {
      final ids = event.channels.map((channel) => channel.channelId).toList();
      if (ids.contains(channelId)) {
        finish(ids);
      }
    });
    if (settled) {
      off();
    } else {
      unsubscribe = off;
      connection.data.subscribe(<String>[channelId]);
    }
    return completer.future;
  }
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
  final id = _string(channel['channelId']);
  if (id == null || id.isEmpty) {
    throw StateError('Data channel.create response did not include channelId.');
  }
  return id;
}

String? _string(Object? value) {
  if (value is String && value.trim().isNotEmpty) {
    return value.trim();
  }
  if (value is num) {
    return value.toString();
  }
  return null;
}
