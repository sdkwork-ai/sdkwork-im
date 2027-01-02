import 'dart:convert';

import 'package:im_sdk_generated/im_sdk_generated.dart';

import 'im_sdk_client.dart';

const String imGameQuickChatSchema =
    'urn:sdkwork:sdkwork-im:message:custom:game.quick_chat';
const String imGameEmoteSchema =
    'urn:sdkwork:sdkwork-im:message:custom:game.emote';
const String imGameSystemNoticeSchema =
    'urn:sdkwork:sdkwork-im:message:custom:game.system_notice';
const String imGameMoveSchemaPrefix =
    'urn:sdkwork:sdkwork-im:message:custom:game.';

String _requireTrimmed(String value, String field) {
  final trimmed = value.trim();
  if (trimmed.isEmpty) {
    throw ArgumentError.value(value, field, '$field must not be empty.');
  }
  return trimmed;
}

String _validateGameKey(String value) {
  final gameKey = _requireTrimmed(value, 'gameKey');
  if (gameKey.length > 64 || RegExp(r'[\s/]').hasMatch(gameKey)) {
    throw ArgumentError.value(
      value,
      'gameKey',
      'gameKey must be at most 64 characters without whitespace or slashes.',
    );
  }
  return gameKey;
}

PostMessageRequest _gameMessageRequest({
  required String schemaRef,
  required Map<String, Object?> payload,
  required String summary,
  String? clientMsgId,
}) {
  final trimmedClientMsgId = clientMsgId?.trim();
  return PostMessageRequest(
    clientMsgId: trimmedClientMsgId == null || trimmedClientMsgId.isEmpty
        ? null
        : trimmedClientMsgId,
    summary: summary,
    parts: <ContentPart>[
      DataContentPart(
        kind: 'data',
        schemaRef: schemaRef,
        encoding: 'application/json',
        payload: jsonEncode(payload),
      ),
    ],
  );
}

/// Builds a game quick-chat message request for the room message endpoint.
PostMessageRequest createImGameQuickChatMessage({
  required String phraseId,
  String? locale,
  String? clientMsgId,
  String? summary,
}) {
  final normalized = _requireTrimmed(phraseId, 'phraseId');
  final normalizedLocale = locale?.trim();
  return _gameMessageRequest(
    schemaRef: imGameQuickChatSchema,
    payload: <String, Object?>{
      'phraseId': normalized,
      if (normalizedLocale != null && normalizedLocale.isNotEmpty)
        'locale': normalizedLocale,
    },
    summary: summary ?? 'Quick chat: $normalized',
    clientMsgId: clientMsgId,
  );
}

/// Builds a game emote message request for the room message endpoint.
PostMessageRequest createImGameEmoteMessage({
  required String emoteId,
  int? slot,
  String? clientMsgId,
  String? summary,
}) {
  final normalized = _requireTrimmed(emoteId, 'emoteId');
  return _gameMessageRequest(
    schemaRef: imGameEmoteSchema,
    payload: <String, Object?>{
      'emoteId': normalized,
      if (slot != null) 'slot': slot,
    },
    summary: summary ?? 'Emote: $normalized',
    clientMsgId: clientMsgId,
  );
}

/// Builds a game system-notice message request for the room message endpoint.
PostMessageRequest createImGameSystemNoticeMessage({
  required String text,
  String? noticeId,
  String? clientMsgId,
  String? summary,
}) {
  final normalized = _requireTrimmed(text, 'text');
  final normalizedNoticeId = noticeId?.trim();
  return _gameMessageRequest(
    schemaRef: imGameSystemNoticeSchema,
    payload: <String, Object?>{
      'text': normalized,
      if (normalizedNoticeId != null && normalizedNoticeId.isNotEmpty)
        'noticeId': normalizedNoticeId,
    },
    summary: summary ?? 'Notice: $normalized',
    clientMsgId: clientMsgId,
  );
}

/// Builds a game move DataPart request for the room message endpoint.
PostMessageRequest createImGameMoveMessage({
  required String gameKey,
  required Map<String, Object?> payload,
  String? clientMsgId,
  String? summary,
}) {
  final normalized = _validateGameKey(gameKey);
  return _gameMessageRequest(
    schemaRef: '${imGameMoveSchemaPrefix}${normalized}.move',
    payload: payload,
    summary: summary ?? 'game move',
    clientMsgId: clientMsgId,
  );
}

/// Convenience room game-chat helpers on the composed Flutter SDK client.
extension ImSdkComposedGameChatClient on ImSdkComposedClient {
  Future<RoomsMessagesCreateResponse201?> postGameQuickChat(
    String roomId,
    String phraseId, {
    String? locale,
    String? clientMsgId,
    String? summary,
  }) {
    return transport.chat.roomsMessagesCreate(
      roomId,
      createImGameQuickChatMessage(
        phraseId: phraseId,
        locale: locale,
        clientMsgId: clientMsgId,
        summary: summary,
      ),
    );
  }

  Future<RoomsMessagesCreateResponse201?> postGameEmote(
    String roomId,
    String emoteId, {
    int? slot,
    String? clientMsgId,
    String? summary,
  }) {
    return transport.chat.roomsMessagesCreate(
      roomId,
      createImGameEmoteMessage(
        emoteId: emoteId,
        slot: slot,
        clientMsgId: clientMsgId,
        summary: summary,
      ),
    );
  }

  Future<RoomsMessagesCreateResponse201?> postGameSystemNotice(
    String roomId,
    String text, {
    String? noticeId,
    String? clientMsgId,
    String? summary,
  }) {
    return transport.chat.roomsMessagesCreate(
      roomId,
      createImGameSystemNoticeMessage(
        text: text,
        noticeId: noticeId,
        clientMsgId: clientMsgId,
        summary: summary,
      ),
    );
  }

  Future<RoomsMessagesCreateResponse201?> postGameMove(
    String roomId, {
    required String gameKey,
    required Map<String, Object?> payload,
    String? clientMsgId,
    String? summary,
  }) {
    return transport.chat.roomsMessagesCreate(
      roomId,
      createImGameMoveMessage(
        gameKey: gameKey,
        payload: payload,
        clientMsgId: clientMsgId,
        summary: summary,
      ),
    );
  }
}
