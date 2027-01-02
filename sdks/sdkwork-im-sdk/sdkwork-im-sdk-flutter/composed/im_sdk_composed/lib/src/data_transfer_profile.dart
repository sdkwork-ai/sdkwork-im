import 'dart:convert';

import 'package:im_sdk_generated/im_sdk_generated.dart';

/// Reserved channel metadata keys describing a game-defined transfer profile.
const String imDataGameKeyMetadataKey = 'sdkwork.game.key';
const String imDataScenarioMetadataKey = 'sdkwork.data.scenario';
const String imDataSchemaMetadataKey = 'sdkwork.data.schema';
const String imDataSchemaVersionMetadataKey = 'sdkwork.data.schemaVersion';

enum ImDataGameScenario {
  realtimeState('realtime-state'),
  reliableEvent('reliable-event'),
  bulkSnapshot('bulk-snapshot'),
  broadcastAnnouncement('broadcast-announcement');

  const ImDataGameScenario(this.wireName);
  final String wireName;
}

class ImDataGameProfile {
  const ImDataGameProfile({
    required this.gameKey,
    required this.scenario,
    required this.schema,
    this.schemaVersion = 1,
    this.name,
    this.mode,
    this.directPeerPrincipalId,
    this.deliveryClass,
    this.allowedProtocols,
    this.ttlMs,
    this.maxMembers,
    this.maxPayloadBytes,
    this.maxRetainedMessages,
    this.metadata,
  });

  final String gameKey;
  final ImDataGameScenario scenario;
  final String schema;
  final int schemaVersion;
  final String? name;
  final String? mode;
  final String? directPeerPrincipalId;
  final String? deliveryClass;
  final List<String>? allowedProtocols;
  final String? ttlMs;
  final int? maxMembers;
  final String? maxPayloadBytes;
  final int? maxRetainedMessages;
  final Map<String, String>? metadata;
}

class ImResolvedDataGameProfile {
  const ImResolvedDataGameProfile({
    required this.gameKey,
    required this.scenario,
    required this.schema,
    required this.schemaVersion,
    required this.name,
    required this.mode,
    required this.deliveryClass,
    required this.allowedProtocols,
    required this.metadata,
    this.directPeerPrincipalId,
    this.ttlMs,
    this.maxMembers,
    this.maxPayloadBytes,
    this.maxRetainedMessages,
  });

  final String gameKey;
  final ImDataGameScenario scenario;
  final String schema;
  final int schemaVersion;
  final String name;
  final String mode;
  final String deliveryClass;
  final List<String> allowedProtocols;
  final Map<String, String> metadata;
  final String? directPeerPrincipalId;
  final String? ttlMs;
  final int? maxMembers;
  final String? maxPayloadBytes;
  final int? maxRetainedMessages;
}

class ImGameDataEnvelope {
  const ImGameDataEnvelope({
    required this.schema,
    required this.schemaVersion,
    required this.gameKey,
    required this.sentAtMs,
    required this.payload,
  });

  final String schema;
  final int schemaVersion;
  final String gameKey;
  final String sentAtMs;
  final Object? payload;

  Map<String, dynamic> toJson() {
    return <String, dynamic>{
      'schema': schema,
      'schemaVersion': schemaVersion,
      'gameKey': gameKey,
      'sentAtMs': sentAtMs,
      'payload': payload,
    };
  }
}

class _ScenarioDefaults {
  const _ScenarioDefaults(this.mode, this.deliveryClass, this.allowedProtocols);
  final String mode;
  final String deliveryClass;
  final List<String> allowedProtocols;
}

const Map<ImDataGameScenario, _ScenarioDefaults> _scenarioDefaults =
    <ImDataGameScenario, _ScenarioDefaults>{
  ImDataGameScenario.realtimeState: _ScenarioDefaults(
    'group',
    'realtime',
    <String>['udp', 'tcp', 'quic', 'websocket'],
  ),
  ImDataGameScenario.reliableEvent: _ScenarioDefaults(
    'group',
    'standard',
    <String>['tcp', 'quic', 'websocket', 'http'],
  ),
  ImDataGameScenario.bulkSnapshot: _ScenarioDefaults(
    'group',
    'bulk',
    <String>['tcp', 'quic', 'websocket', 'http'],
  ),
  ImDataGameScenario.broadcastAnnouncement: _ScenarioDefaults(
    'broadcast',
    'standard',
    <String>['tcp', 'websocket'],
  ),
};

final RegExp _profileTokenPattern = RegExp(r'^[a-z0-9][a-z0-9._-]*$');

String _validateProfileToken(String field, String value, int maxBytes) {
  final normalized = value.trim();
  if (normalized.isEmpty ||
      normalized.length > maxBytes ||
      !_profileTokenPattern.hasMatch(normalized)) {
    throw ArgumentError(
      '$field must match [a-z0-9][a-z0-9._-]* and contain 1 to $maxBytes bytes.',
    );
  }
  return normalized;
}

ImResolvedDataGameProfile resolveImDataGameProfile(ImDataGameProfile profile) {
  final gameKey = _validateProfileToken('gameKey', profile.gameKey, 64);
  final schema = _validateProfileToken('schema', profile.schema, 128);
  final defaults = _scenarioDefaults[profile.scenario];
  if (defaults == null) {
    throw ArgumentError('unsupported data transfer scenario: ${profile.scenario}');
  }
  if (profile.schemaVersion <= 0) {
    throw ArgumentError('schemaVersion must be a positive integer.');
  }
  final mode = profile.mode ?? defaults.mode;
  if (profile.scenario == ImDataGameScenario.broadcastAnnouncement &&
      mode != 'broadcast') {
    throw ArgumentError('scenario broadcast-announcement requires mode "broadcast".');
  }
  if (mode == 'direct' &&
      (profile.directPeerPrincipalId == null ||
          profile.directPeerPrincipalId!.trim().isEmpty)) {
    throw ArgumentError('directPeerPrincipalId is required for direct game channels.');
  }
  if (profile.scenario == ImDataGameScenario.realtimeState &&
      profile.deliveryClass != null &&
      profile.deliveryClass != 'realtime') {
    throw ArgumentError('scenario realtime-state requires deliveryClass "realtime".');
  }
  if (profile.scenario == ImDataGameScenario.reliableEvent &&
      profile.deliveryClass != null &&
      profile.deliveryClass != 'standard') {
    throw ArgumentError('scenario reliable-event requires deliveryClass "standard".');
  }
  if (profile.scenario == ImDataGameScenario.bulkSnapshot &&
      profile.deliveryClass != null &&
      profile.deliveryClass != 'bulk') {
    throw ArgumentError('scenario bulk-snapshot requires deliveryClass "bulk".');
  }
  if (profile.scenario == ImDataGameScenario.broadcastAnnouncement &&
      profile.deliveryClass != null &&
      profile.deliveryClass != 'standard') {
    throw ArgumentError('scenario broadcast-announcement requires deliveryClass "standard".');
  }
  final profileMetadata = profile.metadata;
  if (profileMetadata != null) {
    for (final reservedKey in const <String>[
      imDataGameKeyMetadataKey,
      imDataScenarioMetadataKey,
      imDataSchemaMetadataKey,
      imDataSchemaVersionMetadataKey,
    ]) {
      if (profileMetadata.containsKey(reservedKey)) {
        throw ArgumentError(
          'metadata key $reservedKey is managed by the game data profile helper.',
        );
      }
    }
  }
  final allowedProtocols = List<String>.from(profile.allowedProtocols ?? defaults.allowedProtocols);
  if (allowedProtocols.isEmpty) {
    throw ArgumentError('allowedProtocols must not be empty.');
  }
  final metadata = <String, String>{
    ...?profile.metadata,
    imDataGameKeyMetadataKey: gameKey,
    imDataScenarioMetadataKey: profile.scenario.wireName,
    imDataSchemaMetadataKey: schema,
    imDataSchemaVersionMetadataKey: profile.schemaVersion.toString(),
  };
  return ImResolvedDataGameProfile(
    gameKey: gameKey,
    scenario: profile.scenario,
    schema: schema,
    schemaVersion: profile.schemaVersion,
    name: (profile.name?.trim().isNotEmpty ?? false)
        ? profile.name!.trim()
        : '$gameKey-${profile.scenario.wireName}',
    mode: mode,
    deliveryClass: profile.deliveryClass ?? defaults.deliveryClass,
    allowedProtocols: allowedProtocols,
    metadata: metadata,
    directPeerPrincipalId: mode == 'direct' ? profile.directPeerPrincipalId?.trim() : null,
    ttlMs: _stringifyInt64(profile.ttlMs, 'ttlMs'),
    maxMembers: profile.maxMembers,
    maxPayloadBytes: _stringifyInt64(profile.maxPayloadBytes, 'maxPayloadBytes'),
    maxRetainedMessages: profile.maxRetainedMessages,
  );
}

CreateDataChannelRequest createImDataGameChannelRequest(ImDataGameProfile profile) {
  final resolved = resolveImDataGameProfile(profile);
  return CreateDataChannelRequest(
    name: resolved.name,
    mode: resolved.mode,
    deliveryClass: resolved.deliveryClass,
    allowedProtocols: resolved.allowedProtocols,
    directPeerPrincipalId: resolved.directPeerPrincipalId,
    maxMembers: resolved.maxMembers,
    maxPayloadBytes: resolved.maxPayloadBytes,
    ttlMs: resolved.ttlMs,
    maxRetainedMessages: resolved.maxRetainedMessages,
    metadata: resolved.metadata,
  );
}

ImGameDataEnvelope createImGameDataEnvelope(
  ImDataGameProfile profile,
  Object? payload, {
  String? sentAtMs,
}) {
  final resolved = resolveImDataGameProfile(profile);
  final timestamp = sentAtMs == null
      ? DateTime.now().millisecondsSinceEpoch.toString()
      : _stringifyInt64(sentAtMs, 'sentAtMs')!;
  return ImGameDataEnvelope(
    schema: resolved.schema,
    schemaVersion: resolved.schemaVersion,
    gameKey: resolved.gameKey,
    sentAtMs: timestamp,
    payload: payload,
  );
}

String? _stringifyInt64(String? value, String field) {
  if (value == null) {
    return null;
  }
  final normalized = value.trim();
  if (!RegExp(r'^[0-9]+$').hasMatch(normalized)) {
    throw ArgumentError('$field must be a non-negative decimal int64 string.');
  }
  return normalized;
}

/// Validates and extracts the uniform game data envelope from a decoded map.
ImGameDataEnvelope parseImGameDataEnvelope(Object? value) {
  Object? parsed = value;
  if (parsed is String) {
    parsed = jsonDecode(parsed);
  }
  if (parsed is! Map) {
    throw ArgumentError('game data envelope must be a JSON object.');
  }
  final map = parsed.map((key, item) => MapEntry(key.toString(), item));
  final gameKey = _validateProfileToken('gameKey', '${map['gameKey'] ?? ''}', 64);
  final schema = _validateProfileToken('schema', '${map['schema'] ?? ''}', 128);
  final rawVersion = map['schemaVersion'];
  if (rawVersion is! int || rawVersion <= 0) {
    throw ArgumentError('schemaVersion must be a positive integer.');
  }
  final rawSentAtMs = map['sentAtMs'];
  if (rawSentAtMs == null) {
    throw ArgumentError('sentAtMs must be a non-negative decimal int64 string.');
  }
  final sentAtMs = _stringifyInt64(rawSentAtMs.toString(), 'sentAtMs')!;
  if (!map.containsKey('payload')) {
    throw ArgumentError('game data envelope requires payload.');
  }
  return ImGameDataEnvelope(
    schema: schema,
    schemaVersion: rawVersion,
    gameKey: gameKey,
    sentAtMs: sentAtMs,
    payload: map['payload'],
  );
}
