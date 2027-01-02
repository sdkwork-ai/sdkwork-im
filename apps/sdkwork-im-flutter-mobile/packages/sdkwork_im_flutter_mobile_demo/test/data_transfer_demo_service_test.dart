import 'dart:async';
import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:sdkwork_im_flutter_mobile_core/sdkwork_im_flutter_mobile_core.dart';
import 'package:sdkwork_im_flutter_mobile_demo/sdkwork_im_flutter_mobile_demo.dart';

Map<String, dynamic> _envelope(Map<String, dynamic> data) {
  return <String, dynamic>{
    'code': 0,
    'data': data,
    'traceId': 'test-trace',
  };
}

class _FakeTransport implements ImTransportConnection {
  @override
  ImTransportConnectionState state = ImTransportConnectionState.open;

  @override
  ImTransportCapabilities get capabilities =>
      transportCapabilities[ImTransportKind.websocket]!;

  @override
  ImTransportKind get kind => ImTransportKind.websocket;

  final List<Map<String, dynamic>> sent = <Map<String, dynamic>>[];
  final List<void Function(ImTransportFrame frame)> _messageHandlers =
      <void Function(ImTransportFrame frame)>[];
  final List<void Function(ImTransportCloseEvent event)> _closeHandlers =
      <void Function(ImTransportCloseEvent event)>[];
  final List<void Function(ImTransportErrorEvent event)> _errorHandlers =
      <void Function(ImTransportErrorEvent event)>[];
  int chunkCount = 0;

  void emitPayload(String schema, String kind, Map<String, dynamic> payload) {
    final envelope = jsonEncode(<String, dynamic>{
      'protocol': <String, dynamic>{'family': 'ccp', 'major': 1, 'minor': 0},
      'binding': 'Ws1',
      'kind': kind,
      'schema': schema,
      'scope': null,
      'route': null,
      'flags': <String>[],
      'payload': jsonEncode(payload),
    });
    for (final handler in List<void Function(ImTransportFrame frame)>.from(_messageHandlers)) {
      handler(ImTransportFrame(data: envelope, isBinary: false));
    }
  }

  @override
  void send(ImTransportFrame frame) {
    final raw = frame.data;
    if (raw is! String) {
      return;
    }
    final parsed = jsonDecode(raw);
    if (parsed is! Map) {
      return;
    }
    final record = Map<String, dynamic>.from(parsed);
    sent.add(record);
    final schema = record['schema'] as String? ?? '';
    final payloadRaw = record['payload'];
    final payload = payloadRaw is String
        ? Map<String, dynamic>.from(jsonDecode(payloadRaw) as Map)
        : <String, dynamic>{};
    void respond() {
      if (schema == 'cc.control.hello.v1') {
        emitPayload('cc.control.hello_ack.v1', 'control', <String, dynamic>{
          'type': 'hello_ack',
          'protocol': <String, dynamic>{'family': 'ccp', 'major': 1, 'minor': 0},
          'binding': 'Ws1',
          'capabilities': <String, dynamic>{'items': <String>['payload.json']},
        });
      } else if (schema == 'cc.control.auth_bind.v1') {
        emitPayload('cc.control.auth_ok.v1', 'control', <String, dynamic>{
          'type': 'auth_ok',
          'tenant_id': '100001',
          'principal_id': '1',
          'actor_kind': 'user',
          'device_id': 'd1',
          'session_id': 's1',
        });
      } else if (schema == 'cc.data.subscribe.v1') {
        final channels = (payload['channelIds'] as List<dynamic>? ?? <dynamic>[])
            .map((channelId) => <String, dynamic>{
                  'channelId': channelId,
                  'mode': 'group',
                  'deliveryClass': 'standard',
                  'allowedProtocols': <String>['tcp'],
                  'latestSeq': '0',
                  'ackedSeq': '0',
                  'pendingCount': '0',
                })
            .toList();
        emitPayload('cc.data.subscribed.v1', 'evt', <String, dynamic>{
          'type': 'data.subscribed',
          'channels': channels,
        });
      } else if (schema == 'cc.data.publish.chunk.v1') {
        chunkCount += 1;
        final chunkIndex = payload['chunkIndex'] as int? ?? 0;
        final count = payload['chunkCount'] as int? ?? 1;
        if (chunkIndex + 1 < count) {
          emitPayload('cc.data.publish.chunk_ack.v1', 'evt', <String, dynamic>{
            'type': 'data.publish.chunk_ack',
            'uploadId': payload['uploadId'],
            'chunkIndex': chunkIndex,
            'chunkCount': count,
          });
        } else {
          emitPayload('cc.data.published.v1', 'evt', <String, dynamic>{
            'type': 'data.published',
            'duplicate': false,
            'deliveredLinks': '1',
            'droppedLinks': '0',
            'payloadOmitted': true,
            'message': <String, dynamic>{
              'messageId': 'msg-chunk',
              'channelId': payload['channelId'],
              'seq': '9',
              'senderPrincipalId': '1',
              'senderPrincipalKind': 'user',
              'deliveryClass': 'standard',
              'protocol': 'tcp',
              'priority': 0,
              'contentType': 'application/octet-stream',
              'payload': '',
              'payloadBytes': payload['totalBytes'],
              'createdAtMs': '1000',
              'checksum': payload['checksum'],
            },
          });
        }
      }
    }

    scheduleMicrotask(respond);
  }

  @override
  void close({int? code, String? reason}) {
    state = ImTransportConnectionState.closed;
    final event = ImTransportCloseEvent(
      code: code ?? 1000,
      reason: reason ?? '',
      wasClean: true,
    );
    for (final handler in List<void Function(ImTransportCloseEvent)>.from(_closeHandlers)) {
      handler(event);
    }
  }

  @override
  void Function() onMessage(void Function(ImTransportFrame frame) handler) {
    _messageHandlers.add(handler);
    return () => _messageHandlers.remove(handler);
  }

  @override
  void Function() onOpen(void Function() handler) {
    scheduleMicrotask(handler);
    return () {};
  }

  @override
  void Function() onClose(void Function(ImTransportCloseEvent event) handler) {
    _closeHandlers.add(handler);
    return () => _closeHandlers.remove(handler);
  }

  @override
  void Function() onError(void Function(ImTransportErrorEvent event) handler) {
    _errorHandlers.add(handler);
    return () => _errorHandlers.remove(handler);
  }
}

String _fakeJwt() {
  String segment(Map<String, dynamic> value) =>
      base64Url.encode(utf8.encode(jsonEncode(value))).replaceAll('=', '');
  return '${segment(<String, dynamic>{'alg': 'none'})}.'
      '${segment(<String, dynamic>{'user_id': '1', 'session_id': 's1', 'device_id': 'd1'})}.sig';
}

void main() {
  test('runs every HTTP data-transfer demo feature through the generated SDK', () async {
    final requests = <String>[];
    final server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    unawaited(() async {
      await for (final request in server) {
        final path = request.uri.path;
        requests.add('${request.method} $path');
        final body = await utf8.decoder.bind(request).join();
        if (body.isNotEmpty) {
          jsonDecode(body);
        }
        Map<String, dynamic> response;
        var status = HttpStatus.ok;
        if (request.method == 'POST' && path == '/im/v3/api/data/channels') {
          status = HttpStatus.created;
          response = _envelope(<String, dynamic>{
            'item': <String, dynamic>{'channelId': 'dch_1', 'mode': 'group'},
          });
        } else if (request.method == 'POST' && path == '/im/v3/api/data/channels/dch_1/members') {
          status = HttpStatus.created;
          response = _envelope(<String, dynamic>{
            'item': <String, dynamic>{
              'channelId': 'dch_1',
              'principalId': 'player-2',
              'principalKind': 'user',
              'role': 'member',
            },
          });
        } else if (request.method == 'GET' && path == '/im/v3/api/data/channels/dch_1/members') {
          response = _envelope(<String, dynamic>{
            'items': <Map<String, dynamic>>[
              <String, dynamic>{'channelId': 'dch_1', 'principalId': 'player-2', 'role': 'member'},
            ],
            'pageInfo': <String, dynamic>{'mode': 'cursor', 'hasMore': false},
          });
        } else if (request.method == 'POST' && path == '/im/v3/api/data/channels/dch_1/messages') {
          status = HttpStatus.created;
          response = _envelope(<String, dynamic>{
            'item': <String, dynamic>{
              'duplicate': false,
              'deliveredLinks': '1',
              'droppedLinks': '0',
              'message': <String, dynamic>{
                'messageId': 'msg-1',
                'channelId': 'dch_1',
                'seq': '7',
              },
            },
          });
        } else if (request.method == 'GET' && path == '/im/v3/api/data/channels/dch_1/messages') {
          response = _envelope(<String, dynamic>{
            'items': <Map<String, dynamic>>[
              <String, dynamic>{'messageId': 'msg-1', 'channelId': 'dch_1', 'seq': '7'},
            ],
            'pageInfo': <String, dynamic>{'mode': 'cursor', 'hasMore': false},
          });
        } else if (request.method == 'POST' && path == '/im/v3/api/data/channels/dch_1/ack') {
          response = _envelope(<String, dynamic>{
            'item': <String, dynamic>{
              'channelId': 'dch_1',
              'ackedSeq': '7',
              'trimmedThroughSeq': '0',
            },
          });
        } else if (request.method == 'GET' && path == '/im/v3/api/data/stats') {
          response = _envelope(<String, dynamic>{
            'item': <String, dynamic>{'channelCount': '1'},
          });
        } else if (request.method == 'GET' && path == '/im/v3/api/data/channels') {
          response = _envelope(<String, dynamic>{
            'items': <Map<String, dynamic>>[
              <String, dynamic>{'channelId': 'dch_1', 'mode': 'group'},
            ],
            'pageInfo': <String, dynamic>{'mode': 'cursor', 'hasMore': false},
          });
        } else {
          status = HttpStatus.notFound;
          response = _envelope(<String, dynamic>{'error': 'not found'});
        }
        request.response
          ..statusCode = status
          ..headers.contentType = ContentType.json
          ..write(jsonEncode(response));
        await request.response.close();
      }
    }());

    try {
      final client = SdkworkImClient.withBaseUrl(
        baseUrl: 'http://127.0.0.1:${server.port}',
      );
      final composed = ImSdkComposedClient(
        transport: client,
        websocketBaseUrl: 'ws://127.0.0.1:${server.port}',
      );
      final bundle = ImSdkClientBundle(imSdk: client, composed: composed);
      final service = ImFlutterDataTransferDemoService(resolveClient: () => bundle);
      final direct = await service.runFeature('channel-direct');
      expect(direct['channelId'], 'dch_1');
      final group = await service.runFeature('channel-group');
      expect(group['channelId'], 'dch_1');
      expect((group['member'] as Map)['role'], 'member');
      final broadcast = await service.runFeature('channel-broadcast');
      expect((broadcast['published'] as Map)['duplicate'], false);
      final publish = await service.runFeature('publish-bytes-json', channelId: 'dch_1');
      expect((((publish['published'] as Map)['message'] as Map)['messageId']), 'msg-1');
      final pull = await service.runFeature('pull-ack-recovery', channelId: 'dch_1');
      expect((pull['ack'] as Map)['ackedSeq'], '7');
      final stats = await service.runFeature('stats-pagination');
      expect((stats['stats'] as Map)['channelCount'], '1');
      expect(requests, contains('GET /im/v3/api/data/stats'));
      expect(requests.where((request) => request.startsWith('POST /im/v3/api/data/channels')).length, greaterThanOrEqualTo(3));
    } finally {
      await server.close(force: true);
    }
  });

  test('runs live subscribe and chunked publish through the composed data stream', () async {
    final transport = _FakeTransport();
    final client = SdkworkImClient.withBaseUrl(baseUrl: 'http://127.0.0.1:1');
    final composed = ImSdkComposedClient(
      transport: client,
      websocketBaseUrl: 'ws://127.0.0.1:1',
    );
    final bundle = ImSdkClientBundle(imSdk: client, composed: composed);
    final service = ImFlutterDataTransferDemoService(
      resolveClient: () => bundle,
      connectLive: (bundle, deviceId) async {
        return createImLiveConnection(
          ImCreateLiveConnectionParams(
            websocketBaseUrl: 'ws://127.0.0.1:1',
            accessToken: _fakeJwt(),
            options: ImConnectOptions(deviceId: deviceId),
            transport: transport,
          ),
        );
      },
    );
    final frames = <ImDataFrameEvent>[];
    final live = await service.runFeature(
      'live-subscribe-frames',
      channelId: 'dch_1',
      timeout: const Duration(seconds: 2),
      onFrame: frames.add,
    );
    expect(live['subscribed'], true);
    expect(live['subscribedChannels'], <String>['dch_1']);
    expect(
      transport.sent.any((frame) => frame['schema'] == 'cc.data.subscribe.v1'),
      isTrue,
    );
    transport.emitPayload('cc.data.frame.v1', 'evt', <String, dynamic>{
      'type': 'data.frame',
      'frame': <String, dynamic>{
        'messageId': 'msg-live',
        'channelId': 'dch_1',
        'seq': '3',
        'senderPrincipalId': '1',
        'senderPrincipalKind': 'user',
        'deliveryClass': 'realtime',
        'protocol': 'websocket',
        'priority': 0,
        'contentType': 'application/json',
        'payload': base64Encode(utf8.encode('{"tick":3}')),
        'payloadBytes': '8',
        'createdAtMs': '1000',
        'checksum': '1',
      },
    });
    await Future<void>.delayed(Duration.zero);
    expect(frames, hasLength(1));
    expect(service.lastFrame?.message.messageId, 'msg-live');

    final chunked = await service.runFeature(
      'chunked-large-publish',
      channelId: 'dch_1',
      timeout: const Duration(seconds: 2),
    );
    expect(chunked['bytes'], 100 * 1024);
    expect(chunked['clientMessageId'], isNotEmpty);
    expect((chunked['published'] as Map)['payloadOmitted'], true);
    expect((chunked['published'] as Map)['seq'], '9');
    expect(transport.chunkCount, 4);
    service.disconnect();
  });
}
