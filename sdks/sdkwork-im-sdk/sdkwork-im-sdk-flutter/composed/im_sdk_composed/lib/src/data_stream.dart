import 'dart:convert';

/// Raw payload size per chunk for chunked live stream publishes.
const int imDataStreamPublishChunkBytes = 32 * 1024;

/// Maximum raw payload accepted by live stream publish; use HTTP above this.
const int imDataStreamMaxPublishBytes = 8 * 1024 * 1024;

const String _dataSubscribeSchema = 'cc.data.subscribe.v1';
const String _dataPublishSchema = 'cc.data.publish.v1';
const String _dataPublishChunkSchema = 'cc.data.publish.chunk.v1';
const String _dataPullSchema = 'cc.data.pull.v1';
const String _dataAckSchema = 'cc.data.ack.v1';
const int _maxPendingFragmentMessages = 64;
const int _maxPendingFragmentBytes = 16 * 1024 * 1024;

class ImDataMessage {
  const ImDataMessage({
    required this.messageId,
    required this.channelId,
    required this.seq,
    required this.senderPrincipalId,
    required this.senderPrincipalKind,
    this.senderDeviceId,
    this.clientMessageId,
    required this.deliveryClass,
    required this.protocol,
    required this.priority,
    required this.contentType,
    required this.payload,
    required this.payloadBytes,
    required this.createdAtMs,
    this.expiresAtMs,
    required this.checksum,
  });

  final String messageId;
  final String channelId;
  final String seq;
  final String senderPrincipalId;
  final String senderPrincipalKind;
  final String? senderDeviceId;
  final String? clientMessageId;
  final String deliveryClass;
  final String protocol;
  final int priority;
  final String contentType;
  final String payload;
  final String payloadBytes;
  final String createdAtMs;
  final String? expiresAtMs;
  final String checksum;
}

class ImDataFrameEvent {
  const ImDataFrameEvent({
    required this.channelId,
    this.channelMode,
    required this.message,
    required this.receivedAt,
  });

  final String channelId;
  final String? channelMode;
  final ImDataMessage message;
  final String receivedAt;
}

class ImDataPublishedEvent {
  const ImDataPublishedEvent({
    required this.duplicate,
    required this.deliveredLinks,
    required this.droppedLinks,
    this.payloadOmitted = false,
    required this.message,
  });

  final bool duplicate;
  final String deliveredLinks;
  final String droppedLinks;
  final bool payloadOmitted;
  final ImDataMessage message;
}

class ImDataWindowEvent {
  const ImDataWindowEvent({
    required this.channelId,
    required this.items,
    required this.nextAfterSeq,
    required this.hasMore,
    required this.trimmedThroughSeq,
    required this.ackedSeq,
  });

  final String channelId;
  final List<ImDataMessage> items;
  final String nextAfterSeq;
  final bool hasMore;
  final String trimmedThroughSeq;
  final String ackedSeq;
}

class ImDataAckEvent {
  const ImDataAckEvent({
    required this.channelId,
    required this.ackedSeq,
    required this.trimmedThroughSeq,
  });

  final String channelId;
  final String ackedSeq;
  final String trimmedThroughSeq;
}

class ImDataChannelSubscription {
  const ImDataChannelSubscription({
    required this.channelId,
    required this.mode,
    required this.deliveryClass,
    required this.allowedProtocols,
    required this.latestSeq,
    required this.ackedSeq,
    required this.pendingCount,
  });

  final String channelId;
  final String mode;
  final String deliveryClass;
  final List<String> allowedProtocols;
  final String latestSeq;
  final String ackedSeq;
  final String pendingCount;
}

class ImDataSubscribedEvent {
  const ImDataSubscribedEvent({required this.channels});

  final List<ImDataChannelSubscription> channels;
}

class ImDataErrorEvent {
  const ImDataErrorEvent({
    required this.code,
    required this.message,
    this.retryAfterMs,
  });

  final String code;
  final String message;
  final String? retryAfterMs;
}

class ImDataPublishOptions {
  const ImDataPublishOptions({
    this.clientMessageId,
    this.deliveryClass,
    this.protocol,
    this.priority,
    this.contentType,
    this.ttlMs,
    this.excludeDeviceId,
  });

  final String? clientMessageId;
  final String? deliveryClass;
  final String? protocol;
  final int? priority;
  final String? contentType;
  final String? ttlMs;
  final String? excludeDeviceId;
}

abstract class ImDataStream {
  void subscribe(List<String> channelIds);
  String publish(
    String channelId,
    List<int> payload, [
    ImDataPublishOptions options = const ImDataPublishOptions(),
  ]);
  String publishJson(
    String channelId,
    Object? value, [
    ImDataPublishOptions options = const ImDataPublishOptions(),
  ]);
  void pull(String channelId, {String? afterSeq, int? limit});
  void ack(String channelId, String ackedSeq);
  void Function() onFrame(void Function(ImDataFrameEvent event) handler);
  void Function() onPublished(void Function(ImDataPublishedEvent event) handler);
  void Function() onWindow(void Function(ImDataWindowEvent event) handler);
  void Function() onAcked(void Function(ImDataAckEvent event) handler);
  void Function() onSubscribed(void Function(ImDataSubscribedEvent event) handler);
  void Function() onError(void Function(ImDataErrorEvent event) handler);
}

class ImDataStreamController implements ImDataStream {
  ImDataStreamController._(this._runtime);

  final ImDataStreamRuntimeOptions _runtime;
  final Set<void Function(ImDataFrameEvent)> _frameHandlers = <void Function(ImDataFrameEvent)>{};
  final Set<void Function(ImDataPublishedEvent)> _publishedHandlers = <void Function(ImDataPublishedEvent)>{};
  final Set<void Function(ImDataWindowEvent)> _windowHandlers = <void Function(ImDataWindowEvent)>{};
  final Set<void Function(ImDataAckEvent)> _ackedHandlers = <void Function(ImDataAckEvent)>{};
  final Set<void Function(ImDataSubscribedEvent)> _subscribedHandlers = <void Function(ImDataSubscribedEvent)>{};
  final Set<void Function(ImDataErrorEvent)> _errorHandlers = <void Function(ImDataErrorEvent)>{};
  final Map<String, _PendingFragments> _fragments = <String, _PendingFragments>{};
  List<String> _desiredChannels = <String>[];
  bool _pendingSubscriptionFlush = false;
  int _clientMessageCounter = 0;

  void markReady() {
    if (_desiredChannels.isNotEmpty) {
      _pendingSubscriptionFlush = true;
    }
    _flushSubscriptions();
  }

  @override
  void subscribe(List<String> channelIds) {
    final seen = <String>{};
    final normalized = <String>[];
    for (final channelId in channelIds) {
      final trimmed = channelId.trim();
      if (trimmed.isNotEmpty && seen.add(trimmed)) {
        normalized.add(trimmed);
      }
    }
    _desiredChannels = normalized;
    _pendingSubscriptionFlush = true;
    _flushSubscriptions();
  }

  @override
  String publish(
    String channelId,
    List<int> payload, [
    ImDataPublishOptions options = const ImDataPublishOptions(),
  ]) {
    _assertReady();
    final normalizedChannel = channelId.trim();
    if (normalizedChannel.isEmpty) {
      throw ArgumentError.value(channelId, 'channelId', 'must not be empty');
    }
    if (payload.length > imDataStreamMaxPublishBytes) {
      throw StateError(
        'data stream publish payload exceeds $imDataStreamMaxPublishBytes bytes; '
        'use the HTTP data module publishBytes for larger payloads.',
      );
    }
    _clientMessageCounter += 1;
    final clientMessageId = options.clientMessageId ??
        'im-data-${DateTime.now().millisecondsSinceEpoch}-$_clientMessageCounter';
    final publishOptions = _publishOptions(options);
    if (payload.length <= imDataStreamPublishChunkBytes) {
      _runtime.send(_dataPublishSchema, 'cmd', <String, dynamic>{
        'type': 'data.publish',
        'channelId': normalizedChannel,
        'clientMessageId': clientMessageId,
        'payload': base64Encode(payload),
        ...publishOptions,
      });
      return clientMessageId;
    }
    final chunkCount = (payload.length / imDataStreamPublishChunkBytes).ceil();
    final uploadId =
        'upl-${DateTime.now().millisecondsSinceEpoch}-$_clientMessageCounter';
    final checksum = _fnv1a64(payload).toString();
    for (var chunkIndex = 0; chunkIndex < chunkCount; chunkIndex += 1) {
      final start = chunkIndex * imDataStreamPublishChunkBytes;
      final end = start + imDataStreamPublishChunkBytes < payload.length
          ? start + imDataStreamPublishChunkBytes
          : payload.length;
      _runtime.send(_dataPublishChunkSchema, 'cmd', <String, dynamic>{
        'type': 'data.publish.chunk',
        'uploadId': uploadId,
        'channelId': normalizedChannel,
        'chunkIndex': chunkIndex,
        'chunkCount': chunkCount,
        'totalBytes': payload.length.toString(),
        'checksum': checksum,
        'clientMessageId': clientMessageId,
        'payload': base64Encode(payload.sublist(start, end)),
        ...publishOptions,
      });
    }
    return clientMessageId;
  }

  @override
  String publishJson(
    String channelId,
    Object? value, [
    ImDataPublishOptions options = const ImDataPublishOptions(),
  ]) {
    return publish(
      channelId,
      utf8.encode(jsonEncode(value)),
      ImDataPublishOptions(
        clientMessageId: options.clientMessageId,
        deliveryClass: options.deliveryClass,
        protocol: options.protocol,
        priority: options.priority,
        contentType: options.contentType ?? 'application/json',
        ttlMs: options.ttlMs,
        excludeDeviceId: options.excludeDeviceId,
      ),
    );
  }

  @override
  void pull(String channelId, {String? afterSeq, int? limit}) {
    _assertReady();
    _runtime.send(_dataPullSchema, 'cmd', <String, dynamic>{
      'type': 'data.pull',
      'channelId': channelId.trim(),
      if (afterSeq != null) 'afterSeq': afterSeq,
      if (limit != null) 'limit': limit,
      ..._udpSessionTokenField(),
    });
  }

  @override
  void ack(String channelId, String ackedSeq) {
    _assertReady();
    _runtime.send(_dataAckSchema, 'ack', <String, dynamic>{
      'type': 'data.ack',
      'channelId': channelId.trim(),
      'ackedSeq': ackedSeq,
      ..._udpSessionTokenField(),
    });
  }

  @override
  void Function() onFrame(void Function(ImDataFrameEvent event) handler) {
    _frameHandlers.add(handler);
    return () => _frameHandlers.remove(handler);
  }

  @override
  void Function() onPublished(void Function(ImDataPublishedEvent event) handler) {
    _publishedHandlers.add(handler);
    return () => _publishedHandlers.remove(handler);
  }

  @override
  void Function() onWindow(void Function(ImDataWindowEvent event) handler) {
    _windowHandlers.add(handler);
    return () => _windowHandlers.remove(handler);
  }

  @override
  void Function() onAcked(void Function(ImDataAckEvent event) handler) {
    _ackedHandlers.add(handler);
    return () => _ackedHandlers.remove(handler);
  }

  @override
  void Function() onSubscribed(void Function(ImDataSubscribedEvent event) handler) {
    _subscribedHandlers.add(handler);
    return () => _subscribedHandlers.remove(handler);
  }

  @override
  void Function() onError(void Function(ImDataErrorEvent event) handler) {
    _errorHandlers.add(handler);
    return () => _errorHandlers.remove(handler);
  }

  /// Handles one unwrapped business payload. Returns true when consumed.
  bool handleInboundFrame(Map<String, dynamic> frame) {
    final frameType = _pickString(frame['type']);
    if (frameType == null) {
      return false;
    }
    if (frameType == 'error') {
      final code = _pickString(frame['code']) ?? '';
      if (!code.startsWith('data_')) {
        return false;
      }
      _emit(_errorHandlers, ImDataErrorEvent(
        code: code,
        message: _pickString(frame['message']) ?? 'data transfer error',
        retryAfterMs: _pickString(frame['retryAfterMs']),
      ));
      return true;
    }
    switch (frameType) {
      case 'data.frame':
        final rawFrame = frame['frame'];
        if (rawFrame is! Map) {
          return true;
        }
        final message = _parseMessage(rawFrame);
        if (message == null) {
          return true;
        }
        _emit(_frameHandlers, ImDataFrameEvent(
          channelId: message.channelId,
          channelMode: _pickString(frame['channelMode']),
          message: message,
          receivedAt: DateTime.now().toUtc().toIso8601String(),
        ));
        return true;
      case 'data.fragment':
        _handleFragment(frame);
        return true;
      case 'data.publish.chunk_ack':
        return true;
      case 'data.published':
        final rawMessage = frame['message'];
        final message = rawMessage is Map ? _parseMessage(rawMessage) : null;
        if (message != null) {
          _emit(_publishedHandlers, ImDataPublishedEvent(
            duplicate: frame['duplicate'] == true,
            deliveredLinks: _pickString(frame['deliveredLinks']) ?? '0',
            droppedLinks: _pickString(frame['droppedLinks']) ?? '0',
            payloadOmitted: frame['payloadOmitted'] == true,
            message: message,
          ));
        }
        return true;
      case 'data.window':
        final rawItems = frame['items'];
        final items = <ImDataMessage>[];
        if (rawItems is List) {
          for (final item in rawItems) {
            if (item is Map) {
              final message = _parseMessage(item);
              if (message != null) {
                items.add(message);
              }
            }
          }
        }
        _emit(_windowHandlers, ImDataWindowEvent(
          channelId: _pickString(frame['channelId']) ?? '',
          items: items,
          nextAfterSeq: _pickString(frame['nextAfterSeq']) ?? '0',
          hasMore: frame['hasMore'] == true,
          trimmedThroughSeq: _pickString(frame['trimmedThroughSeq']) ?? '0',
          ackedSeq: _pickString(frame['ackedSeq']) ?? '0',
        ));
        return true;
      case 'data.acked':
        _emit(_ackedHandlers, ImDataAckEvent(
          channelId: _pickString(frame['channelId']) ?? '',
          ackedSeq: _pickString(frame['ackedSeq']) ?? '0',
          trimmedThroughSeq: _pickString(frame['trimmedThroughSeq']) ?? '0',
        ));
        return true;
      case 'data.subscribed':
        final rawChannels = frame['channels'];
        final channels = <ImDataChannelSubscription>[];
        if (rawChannels is List) {
          for (final item in rawChannels) {
            if (item is! Map) {
              continue;
            }
            final allowed = <String>[];
            final rawAllowed = item['allowedProtocols'];
            if (rawAllowed is List) {
              for (final value in rawAllowed) {
                if (value is String) {
                  allowed.add(value);
                }
              }
            }
            channels.add(ImDataChannelSubscription(
              channelId: _pickString(item['channelId']) ?? '',
              mode: _pickString(item['mode']) ?? 'group',
              deliveryClass: _pickString(item['deliveryClass']) ?? 'realtime',
              allowedProtocols: allowed,
              latestSeq: _pickString(item['latestSeq']) ?? '0',
              ackedSeq: _pickString(item['ackedSeq']) ?? '0',
              pendingCount: _pickString(item['pendingCount']) ?? '0',
            ));
          }
        }
        _emit(_subscribedHandlers, ImDataSubscribedEvent(channels: channels));
        return true;
      default:
        return false;
    }
  }

  Map<String, dynamic> _publishOptions(ImDataPublishOptions options) {
    return <String, dynamic>{
      if (options.deliveryClass != null) 'deliveryClass': options.deliveryClass,
      if (options.protocol != null) 'protocol': options.protocol,
      if (options.priority != null) 'priority': options.priority,
      if (options.contentType != null) 'contentType': options.contentType,
      if (options.ttlMs != null) 'ttlMs': options.ttlMs,
      if (options.excludeDeviceId != null) 'excludeDeviceId': options.excludeDeviceId,
      ..._udpSessionTokenField(),
    };
  }

  void _assertReady() {
    if (!_runtime.isReady()) {
      throw StateError('Data stream is not connected yet.');
    }
  }

  Map<String, String> _udpSessionTokenField() {
    if (!_runtime.isUdpTransport()) {
      return const <String, String>{};
    }
    final token = _runtime.getUdpSessionToken();
    return token == null || token.isEmpty ? const <String, String>{} : <String, String>{'dataSessionToken': token};
  }

  void _flushSubscriptions() {
    if (!_pendingSubscriptionFlush || !_runtime.isReady()) {
      return;
    }
    _pendingSubscriptionFlush = false;
    _runtime.send(_dataSubscribeSchema, 'cmd', <String, dynamic>{
      'type': 'data.subscribe',
      'channelIds': List<String>.from(_desiredChannels),
      ..._udpSessionTokenField(),
    });
  }

  void _handleFragment(Map<String, dynamic> frame) {
    final messageId = _pickString(frame['messageId']);
    final fragmentCount = _pickInt(frame['fragmentCount']);
    final fragmentIndex = _pickInt(frame['fragmentIndex']);
    final totalBytes = _pickInt(frame['totalBytes']);
    final checksum = _pickString(frame['checksum']);
    final payloadBase64 = frame['payload'] is String ? frame['payload'] as String : '';
    if (messageId == null ||
        fragmentCount == null ||
        fragmentCount <= 0 ||
        fragmentIndex == null ||
        fragmentIndex < 0 ||
        fragmentIndex >= fragmentCount ||
        totalBytes == null ||
        totalBytes <= 0 ||
        totalBytes > _maxPendingFragmentBytes ||
        checksum == null ||
        payloadBase64.isEmpty) {
      _emitError('data_fragment_invalid', 'Received malformed data fragment.');
      return;
    }
    var pending = _fragments[messageId];
    if (pending == null) {
      if (_fragments.length >= _maxPendingFragmentMessages) {
        _fragments.remove(_fragments.keys.first);
      }
      pending = _PendingFragments(
        fragmentCount: fragmentCount,
        totalBytes: totalBytes,
        checksum: checksum,
        meta: Map<String, dynamic>.from(frame),
      );
      _fragments[messageId] = pending;
    }
    if (pending.fragmentCount != fragmentCount ||
        pending.totalBytes != totalBytes ||
        pending.checksum != checksum) {
      _fragments.remove(messageId);
      _emitError('data_fragment_invalid', 'Conflicting data fragment metadata.');
      return;
    }
    if (pending.chunks.containsKey(fragmentIndex)) {
      return;
    }
    final List<int> chunk;
    try {
      chunk = base64Decode(payloadBase64);
    } catch (_) {
      _fragments.remove(messageId);
      _emitError('data_fragment_invalid', 'Data fragment payload is not valid base64.');
      return;
    }
    if (pending.receivedBytes + chunk.length > pending.totalBytes) {
      _fragments.remove(messageId);
      _emitError('data_fragment_invalid', 'Data fragment exceeds declared total bytes.');
      return;
    }
    pending.chunks[fragmentIndex] = chunk;
    pending.receivedBytes += chunk.length;
    if (pending.chunks.length < pending.fragmentCount) {
      return;
    }
    _fragments.remove(messageId);
    if (pending.receivedBytes != pending.totalBytes) {
      _emitError('data_fragment_invalid', 'Reassembled data payload length mismatch.');
      return;
    }
    final assembled = List<int>.filled(pending.totalBytes, 0);
    var offset = 0;
    for (var index = 0; index < pending.fragmentCount; index += 1) {
      final part = pending.chunks[index];
      if (part == null) {
        _emitError('data_fragment_invalid', 'Reassembled data payload is incomplete.');
        return;
      }
      for (var i = 0; i < part.length; i += 1) {
        assembled[offset + i] = part[i];
      }
      offset += part.length;
    }
    if (_fnv1a64(assembled).toString() != checksum) {
      _emitError('data_fragment_invalid', 'Reassembled data payload checksum mismatch.');
      return;
    }
    final message = _parseMessage(<String, dynamic>{
      ...pending.meta,
      'payload': base64Encode(assembled),
      'payloadBytes': assembled.length.toString(),
    });
    if (message == null) {
      _emitError('data_fragment_invalid', 'Reassembled data message metadata is invalid.');
      return;
    }
    _emit(_frameHandlers, ImDataFrameEvent(
      channelId: message.channelId,
      channelMode: _pickString(pending.meta['channelMode']),
      message: message,
      receivedAt: DateTime.now().toUtc().toIso8601String(),
    ));
  }

  void _emitError(String code, String message) {
    _emit(_errorHandlers, ImDataErrorEvent(code: code, message: message));
  }

  void _emit<T>(Set<void Function(T)> handlers, T event) {
    for (final handler in List<void Function(T)>.from(handlers)) {
      handler(event);
    }
  }
}

class ImDataStreamRuntimeOptions {
  const ImDataStreamRuntimeOptions({
    required this.send,
    required this.isReady,
    required this.getUdpSessionToken,
    required this.isUdpTransport,
  });

  final void Function(String schema, String kind, Map<String, dynamic> payload) send;
  final bool Function() isReady;
  final String? Function() getUdpSessionToken;
  final bool Function() isUdpTransport;
}

ImDataStreamController createImDataStream(ImDataStreamRuntimeOptions runtime) {
  return ImDataStreamController._(runtime);
}

class _PendingFragments {
  _PendingFragments({
    required this.fragmentCount,
    required this.totalBytes,
    required this.checksum,
    required this.meta,
  });

  final int fragmentCount;
  final int totalBytes;
  final String checksum;
  final Map<String, dynamic> meta;
  final Map<int, List<int>> chunks = <int, List<int>>{};
  int receivedBytes = 0;
}

ImDataMessage? _parseMessage(Object? value) {
  if (value is! Map) {
    return null;
  }
  final record = Map<String, dynamic>.from(value);
  final messageId = _pickString(record['messageId']);
  final channelId = _pickString(record['channelId']);
  if (messageId == null || channelId == null) {
    return null;
  }
  final deliveryClass = _pickString(record['deliveryClass']);
  final protocol = _pickString(record['protocol']);
  return ImDataMessage(
    messageId: messageId,
    channelId: channelId,
    seq: _pickString(record['seq']) ?? '0',
    senderPrincipalId: _pickString(record['senderPrincipalId']) ?? '',
    senderPrincipalKind: _pickString(record['senderPrincipalKind']) ?? 'user',
    senderDeviceId: record['senderDeviceId'] is String ? record['senderDeviceId'] as String : null,
    clientMessageId: record['clientMessageId'] is String ? record['clientMessageId'] as String : null,
    deliveryClass: deliveryClass == 'standard' || deliveryClass == 'bulk' ? deliveryClass! : 'realtime',
    protocol: protocol == 'tcp' || protocol == 'quic' || protocol == 'websocket' || protocol == 'http' ? protocol! : 'udp',
    priority: _pickInt(record['priority']) ?? 0,
    contentType: _pickString(record['contentType']) ?? 'application/octet-stream',
    payload: record['payload'] is String ? record['payload'] as String : '',
    payloadBytes: _pickString(record['payloadBytes']) ?? '0',
    createdAtMs: _pickString(record['createdAtMs']) ?? '0',
    expiresAtMs: _pickString(record['expiresAtMs']),
    checksum: _pickString(record['checksum']) ?? '0',
  );
}

String? _pickString(Object? value) {
  if (value is String && value.trim().isNotEmpty) {
    return value.trim();
  }
  if (value is num && value.isFinite) {
    return value.toString();
  }
  return null;
}

int? _pickInt(Object? value) {
  if (value is int) {
    return value;
  }
  if (value is num && value.isFinite) {
    return value.toInt();
  }
  if (value is String) {
    return int.tryParse(value.trim());
  }
  return null;
}

BigInt _fnv1a64(List<int> bytes) {
  final prime = BigInt.parse('0x100000001b3');
  final mask = BigInt.parse('0xffffffffffffffff');
  var hash = BigInt.parse('0xcbf29ce484222325');
  for (final byte in bytes) {
    hash = hash ^ BigInt.from(byte);
    hash = (hash * prime) & mask;
  }
  return hash;
}
