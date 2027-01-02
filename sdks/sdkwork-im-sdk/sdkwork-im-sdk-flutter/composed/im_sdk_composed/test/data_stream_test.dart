import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:im_sdk_composed/im_sdk_composed.dart';

class _SentFrame {
  const _SentFrame(this.schema, this.kind, this.payload);
  final String schema;
  final String kind;
  final Map<String, dynamic> payload;
}

class _FakeRuntime {
  bool ready = false;
  bool udp = false;
  String? udpToken;
  final List<_SentFrame> sent = <_SentFrame>[];

  ImDataStreamController createStream() {
    return createImDataStream(ImDataStreamRuntimeOptions(
      send: (schema, kind, payload) {
        sent.add(_SentFrame(schema, kind, payload));
      },
      isReady: () => ready,
      getUdpSessionToken: () => udpToken,
      isUdpTransport: () => udp,
    ));
  }
}

Map<String, dynamic> _message({
  String messageId = 'msg-1',
  String channelId = 'dch_1',
  String seq = '1',
}) {
  return <String, dynamic>{
    'messageId': messageId,
    'channelId': channelId,
    'seq': seq,
    'senderPrincipalId': 'p1',
    'senderPrincipalKind': 'user',
    'deliveryClass': 'standard',
    'protocol': 'tcp',
    'priority': 0,
    'contentType': 'application/json',
    'payload': base64Encode(utf8.encode('{"x":1}')),
    'payloadBytes': '7',
    'createdAtMs': '1000',
    'checksum': '42',
  };
}

void main() {
  test('flushes subscriptions after ready and sends normalized publish/pull/ack', () {
    final fake = _FakeRuntime();
    final stream = fake.createStream();

    stream.subscribe(<String>['dch_a', 'dch_b', 'dch_a']);
    expect(fake.sent, isEmpty);
    fake.ready = true;
    stream.markReady();
    expect(fake.sent, hasLength(1));
    expect(fake.sent.first.schema, 'cc.data.subscribe.v1');
    expect(fake.sent.first.payload['channelIds'], <String>['dch_a', 'dch_b']);

    final clientMessageId = stream.publish(
      ' dch_a ',
      <int>[1, 2, 3],
      const ImDataPublishOptions(
        clientMessageId: 'cm-1',
        deliveryClass: 'realtime',
        protocol: 'udp',
        priority: 5,
        contentType: 'application/octet-stream',
      ),
    );
    expect(clientMessageId, 'cm-1');
    expect(fake.sent.last.schema, 'cc.data.publish.v1');
    expect(fake.sent.last.payload['type'], 'data.publish');
    expect(fake.sent.last.payload['channelId'], 'dch_a');
    expect(fake.sent.last.payload['payload'], base64Encode(<int>[1, 2, 3]));

    stream.pull('dch_a', afterSeq: '9', limit: 20);
    expect(fake.sent.last.schema, 'cc.data.pull.v1');
    expect(fake.sent.last.payload['afterSeq'], '9');
    expect(fake.sent.last.payload['limit'], 20);

    stream.ack('dch_a', '10');
    expect(fake.sent.last.schema, 'cc.data.ack.v1');
    expect(fake.sent.last.kind, 'ack');
    expect(fake.sent.last.payload['ackedSeq'], '10');

    stream.publishJson('dch_a', <String, dynamic>{'tick': 7});
    expect(fake.sent.last.payload['contentType'], 'application/json');
    expect(
      utf8.decode(base64Decode(fake.sent.last.payload['payload'] as String)),
      '{"tick":7}',
    );
  });

  test('attaches UDP data session token only for UDP transport', () {
    final fake = _FakeRuntime();
    final stream = fake.createStream();
    fake.ready = true;
    stream.markReady();

    fake.udp = true;
    fake.udpToken = 'udp-token-1';
    stream.ack('dch_a', '3');
    expect(fake.sent.last.payload['dataSessionToken'], 'udp-token-1');

    fake.udp = false;
    stream.ack('dch_a', '4');
    expect(fake.sent.last.payload.containsKey('dataSessionToken'), isFalse);
  });

  test('chunks large live stream publishes and rejects payloads above the maximum', () {
    final fake = _FakeRuntime();
    final stream = fake.createStream();
    fake.ready = true;
    stream.markReady();
    fake.sent.clear();

    final payload = List<int>.generate(100 * 1024, (index) => index % 251);
    final clientMessageId = stream.publish(
      'dch_1',
      payload,
      const ImDataPublishOptions(
        clientMessageId: 'chunk-1',
        deliveryClass: 'standard',
        protocol: 'tcp',
      ),
    );
    expect(clientMessageId, 'chunk-1');
    expect(fake.sent, hasLength(4));
    for (var index = 0; index < fake.sent.length; index += 1) {
      final item = fake.sent[index];
      expect(item.schema, 'cc.data.publish.chunk.v1');
      expect(item.payload['type'], 'data.publish.chunk');
      expect(item.payload['chunkIndex'], index);
      expect(item.payload['chunkCount'], 4);
      expect(item.payload['totalBytes'], '102400');
      expect(item.payload['deliveryClass'], 'standard');
      expect(item.payload['clientMessageId'], 'chunk-1');
      expect(item.payload['uploadId'], isNotEmpty);
      expect(item.payload['checksum'], isNotEmpty);
    }
    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.publish.chunk_ack',
        'uploadId': 'up',
        'chunkIndex': 0,
        'chunkCount': 4,
      }),
      isTrue,
    );

    expect(
      () => stream.publish('dch_1', List<int>.filled(imDataStreamMaxPublishBytes + 1, 0)),
      throwsStateError,
    );
  });

  test('dispatches data frames, windows, ack, published and error payloads', () {
    final fake = _FakeRuntime();
    final stream = fake.createStream();
    final frames = <ImDataFrameEvent>[];
    final windows = <ImDataWindowEvent>[];
    final published = <ImDataPublishedEvent>[];
    final acked = <ImDataAckEvent>[];
    final subscribed = <ImDataSubscribedEvent>[];
    final errors = <ImDataErrorEvent>[];
    final offFrame = stream.onFrame(frames.add);
    stream.onWindow(windows.add);
    stream.onPublished(published.add);
    stream.onAcked(acked.add);
    stream.onSubscribed(subscribed.add);
    stream.onError(errors.add);

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.frame',
        'channelMode': 'group',
        'frame': _message(),
      }),
      isTrue,
    );
    expect(frames, hasLength(1));
    expect(frames.first.channelMode, 'group');
    expect(frames.first.message.messageId, 'msg-1');

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.published',
        'duplicate': false,
        'deliveredLinks': '2',
        'droppedLinks': '0',
        'payloadOmitted': true,
        'message': _message(seq: '2'),
      }),
      isTrue,
    );
    expect(published.single.payloadOmitted, isTrue);
    expect(published.single.deliveredLinks, '2');

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.window',
        'channelId': 'dch_1',
        'items': <Map<String, dynamic>>[_message(seq: '3')],
        'nextAfterSeq': '3',
        'hasMore': true,
        'trimmedThroughSeq': '0',
        'ackedSeq': '1',
      }),
      isTrue,
    );
    expect(windows.single.items.single.seq, '3');
    expect(windows.single.hasMore, isTrue);

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.acked',
        'channelId': 'dch_1',
        'ackedSeq': '3',
        'trimmedThroughSeq': '1',
      }),
      isTrue,
    );
    expect(acked.single.ackedSeq, '3');

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.subscribed',
        'channels': <Map<String, dynamic>>[
          <String, dynamic>{
            'channelId': 'dch_1',
            'mode': 'group',
            'deliveryClass': 'standard',
            'allowedProtocols': <String>['tcp'],
            'latestSeq': '3',
            'ackedSeq': '1',
            'pendingCount': '2',
          },
        ],
      }),
      isTrue,
    );
    expect(subscribed.single.channels.single.channelId, 'dch_1');

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'error',
        'code': 'data_rate_limited',
        'message': 'slow down',
        'retryAfterMs': '500',
      }),
      isTrue,
    );
    expect(errors.single.code, 'data_rate_limited');
    expect(errors.single.retryAfterMs, '500');

    offFrame();
    stream.handleInboundFrame(<String, dynamic>{
      'type': 'data.frame',
      'frame': _message(messageId: 'msg-2'),
    });
    expect(frames, hasLength(1));
  });

  test('reassembles fragmented UDP frames out of order and validates checksum', () {
    final fake = _FakeRuntime();
    final stream = fake.createStream();
    final frames = <ImDataFrameEvent>[];
    final errors = <ImDataErrorEvent>[];
    stream.onFrame(frames.add);
    stream.onError(errors.add);

    final payload = utf8.encode('hello fragmented world');
    final checksum = payload.fold<BigInt>(
      BigInt.parse('0xcbf29ce484222325'),
      (hash, byte) {
        final prime = BigInt.parse('0x100000001b3');
        final mask = BigInt.parse('0xffffffffffffffff');
        return ((hash ^ BigInt.from(byte)) * prime) & mask;
      },
    ).toString();
    final first = payload.sublist(0, 7);
    final second = payload.sublist(7);

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.fragment',
        'messageId': 'msg-frag',
        'channelId': 'dch_1',
        'seq': '5',
        'senderPrincipalId': 'p1',
        'senderPrincipalKind': 'user',
        'deliveryClass': 'realtime',
        'protocol': 'udp',
        'priority': 0,
        'contentType': 'text/plain',
        'payloadBytes': payload.length.toString(),
        'createdAtMs': '1000',
        'fragmentCount': 2,
        'fragmentIndex': 1,
        'totalBytes': payload.length,
        'checksum': checksum,
        'payload': base64Encode(second),
      }),
      isTrue,
    );
    expect(frames, isEmpty);

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.fragment',
        'messageId': 'msg-frag',
        'channelId': 'dch_1',
        'seq': '5',
        'senderPrincipalId': 'p1',
        'senderPrincipalKind': 'user',
        'deliveryClass': 'realtime',
        'protocol': 'udp',
        'priority': 0,
        'contentType': 'text/plain',
        'payloadBytes': payload.length.toString(),
        'createdAtMs': '1000',
        'fragmentCount': 2,
        'fragmentIndex': 0,
        'totalBytes': payload.length,
        'checksum': checksum,
        'payload': base64Encode(first),
      }),
      isTrue,
    );
    expect(frames, hasLength(1));
    expect(
      utf8.decode(base64Decode(frames.single.message.payload)),
      'hello fragmented world',
    );

    expect(
      stream.handleInboundFrame(<String, dynamic>{
        'type': 'data.fragment',
        'messageId': 'msg-bad',
        'channelId': 'dch_1',
        'fragmentCount': 1,
        'fragmentIndex': 0,
        'totalBytes': 3,
        'checksum': '0',
        'payload': base64Encode(<int>[1, 2, 3]),
      }),
      isTrue,
    );
    expect(errors.single.code, 'data_fragment_invalid');
  });
}
