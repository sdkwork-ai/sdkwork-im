import 'dart:convert';

import 'package:flutter_test/flutter_test.dart';
import 'package:im_sdk_composed/im_sdk_composed.dart';
import 'package:im_sdk_generated/im_sdk_generated.dart';

void main() {
  test('builds game quick chat, emote, notice, and move message requests', () {
    final quickChat = createImGameQuickChatMessage(
      phraseId: 'attack_mid',
      locale: 'en-US',
      clientMsgId: 'q-1',
    );
    expect(quickChat.summary, 'Quick chat: attack_mid');
    expect(quickChat.clientMsgId, 'q-1');
    final quickPart = quickChat.parts!.single as DataContentPart;
    expect(quickPart.schemaRef, imGameQuickChatSchema);
    expect(quickPart.encoding, 'application/json');
    expect(jsonDecode(quickPart.payload), <String, dynamic>{
      'phraseId': 'attack_mid',
      'locale': 'en-US',
    });

    final emote = createImGameEmoteMessage(emoteId: 'gg', slot: 2);
    expect(emote.summary, 'Emote: gg');
    final emotePart = emote.parts!.single as DataContentPart;
    expect(emotePart.schemaRef, imGameEmoteSchema);
    expect(jsonDecode(emotePart.payload), <String, dynamic>{
      'emoteId': 'gg',
      'slot': 2,
    });

    final notice = createImGameSystemNoticeMessage(
      text: 'Match starting',
      noticeId: 'match_start',
    );
    expect(notice.summary, 'Notice: Match starting');
    final noticePart = notice.parts!.single as DataContentPart;
    expect(noticePart.schemaRef, imGameSystemNoticeSchema);
    expect(jsonDecode(noticePart.payload), <String, dynamic>{
      'text': 'Match starting',
      'noticeId': 'match_start',
    });

    final move = createImGameMoveMessage(
      gameKey: 'chess',
      payload: <String, Object?>{'from': 'e2', 'to': 'e4'},
    );
    final movePart = move.parts!.single as DataContentPart;
    expect(movePart.schemaRef, '${imGameMoveSchemaPrefix}chess.move');
    expect(jsonDecode(movePart.payload), <String, dynamic>{
      'from': 'e2',
      'to': 'e4',
    });
  });

  test('rejects empty or invalid game identifiers before dispatch', () {
    expect(
      () => createImGameQuickChatMessage(phraseId: '  '),
      throwsArgumentError,
    );
    expect(
      () => createImGameEmoteMessage(emoteId: ''),
      throwsArgumentError,
    );
    expect(
      () => createImGameSystemNoticeMessage(text: ''),
      throwsArgumentError,
    );
    expect(
      () => createImGameMoveMessage(
        gameKey: 'bad key',
        payload: <String, Object?>{},
      ),
      throwsArgumentError,
    );
  });
}
