import 'dart:convert';

import 'package:im_sdk_generated/im_sdk_generated.dart';

const String gameQuickChatSchema =
    'urn:sdkwork:sdkwork-im:message:custom:game.quick_chat';
const String gameEmoteSchema =
    'urn:sdkwork:sdkwork-im:message:custom:game.emote';
const String gameSystemNoticeSchema =
    'urn:sdkwork:sdkwork-im:message:custom:game.system_notice';

enum GameMessageKind { quickChat, emote, systemNotice }

/// Parsed game `DataPart` descriptor used by the chat transcript UI.
class GameMessageDescriptor {
  const GameMessageDescriptor({
    required this.kind,
    this.phraseId,
    this.locale,
    this.emoteId,
    this.slot,
    this.noticeId,
    this.text,
  });

  final GameMessageKind kind;
  final String? phraseId;
  final String? locale;
  final String? emoteId;
  final int? slot;
  final String? noticeId;
  final String? text;

  /// Content-free fallback label when the server summary is absent.
  String get fallbackLabel {
    switch (kind) {
      case GameMessageKind.quickChat:
        return phraseId ?? '';
      case GameMessageKind.emote:
        return emoteId ?? '';
      case GameMessageKind.systemNotice:
        return text ?? noticeId ?? '';
    }
  }
}

Map<String, dynamic> _decodePayload(String rawPayload) {
  if (rawPayload.trim().isEmpty) {
    return const <String, dynamic>{};
  }
  try {
    final decoded = jsonDecode(rawPayload);
    if (decoded is Map<String, dynamic>) {
      return decoded;
    }
    if (decoded is Map) {
      return decoded.map((key, value) => MapEntry(key.toString(), value));
    }
  } on FormatException {
    return const <String, dynamic>{};
  }
  return const <String, dynamic>{};
}

String? _trimmedString(Object? value) {
  if (value is! String) {
    return null;
  }
  final trimmed = value.trim();
  return trimmed.isEmpty ? null : trimmed;
}

/// Extracts the first known game message descriptor from a message body.
GameMessageDescriptor? resolveGameMessage(ConversationMessageEntry entry) {
  for (final part in entry.body.parts) {
    if (part is! DataContentPart) {
      continue;
    }
    final payload = _decodePayload(part.payload);
    switch (part.schemaRef) {
      case gameQuickChatSchema:
        final phraseId = _trimmedString(payload['phraseId']);
        if (phraseId != null) {
          return GameMessageDescriptor(
            kind: GameMessageKind.quickChat,
            phraseId: phraseId,
            locale: _trimmedString(payload['locale']),
          );
        }
      case gameEmoteSchema:
        final emoteId = _trimmedString(payload['emoteId']);
        if (emoteId != null) {
          final rawSlot = payload['slot'];
          return GameMessageDescriptor(
            kind: GameMessageKind.emote,
            emoteId: emoteId,
            slot: rawSlot is num ? rawSlot.toInt() : null,
          );
        }
      case gameSystemNoticeSchema:
        final text = _trimmedString(payload['text']);
        if (text != null) {
          return GameMessageDescriptor(
            kind: GameMessageKind.systemNotice,
            text: text,
            noticeId: _trimmedString(payload['noticeId']),
          );
        }
    }
  }
  return null;
}
