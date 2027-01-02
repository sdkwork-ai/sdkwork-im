import 'package:flutter_test/flutter_test.dart';
import 'package:im_sdk_composed/im_sdk_composed.dart';

void main() {
  test('resolves uniform scenario defaults and reserved metadata', () {
    final realtime = resolveImDataGameProfile(const ImDataGameProfile(
      gameKey: 'moba-arena',
      scenario: ImDataGameScenario.realtimeState,
      schema: 'game.moba.position.v1',
      maxMembers: 10,
      maxPayloadBytes: '4096',
      metadata: <String, String>{'moba.region': 'cn-east'},
    ));
    expect(realtime.mode, 'group');
    expect(realtime.deliveryClass, 'realtime');
    expect(realtime.allowedProtocols, <String>['udp', 'tcp', 'quic', 'websocket']);
    expect(realtime.metadata[imDataGameKeyMetadataKey], 'moba-arena');
    expect(realtime.metadata[imDataScenarioMetadataKey], 'realtime-state');
    expect(realtime.metadata[imDataSchemaMetadataKey], 'game.moba.position.v1');
    expect(realtime.metadata[imDataSchemaVersionMetadataKey], '1');
    expect(realtime.metadata['moba.region'], 'cn-east');
    expect(realtime.maxPayloadBytes, '4096');

    final request = createImDataGameChannelRequest(const ImDataGameProfile(
      gameKey: 'world',
      scenario: ImDataGameScenario.broadcastAnnouncement,
      schema: 'game.world.notice.v1',
      schemaVersion: 2,
    ));
    expect(request.mode, 'broadcast');
    expect(request.deliveryClass, 'standard');
    expect(request.allowedProtocols, <String>['tcp', 'websocket']);
    expect(request.metadata?[imDataSchemaVersionMetadataKey], '2');

    final snapshot = resolveImDataGameProfile(const ImDataGameProfile(
      gameKey: 'replay',
      scenario: ImDataGameScenario.bulkSnapshot,
      schema: 'game.replay.snapshot.v1',
    ));
    expect(snapshot.deliveryClass, 'bulk');

    final direct = resolveImDataGameProfile(const ImDataGameProfile(
      gameKey: 'chess',
      scenario: ImDataGameScenario.reliableEvent,
      schema: 'game.chess.move.v1',
      mode: 'direct',
      directPeerPrincipalId: 'player-2',
    ));
    expect(direct.mode, 'direct');
    expect(direct.directPeerPrincipalId, 'player-2');
  });

  test('rejects invalid scenario, schema, and reserved metadata overrides', () {
    expect(
      () => resolveImDataGameProfile(const ImDataGameProfile(
        gameKey: 'chess',
        scenario: ImDataGameScenario.realtimeState,
        schema: 'game.chess.move.v1',
        deliveryClass: 'standard',
      )),
      throwsArgumentError,
    );
    expect(
      () => resolveImDataGameProfile(const ImDataGameProfile(
        gameKey: 'world',
        scenario: ImDataGameScenario.broadcastAnnouncement,
        schema: 'game.world.notice.v1',
        mode: 'group',
      )),
      throwsArgumentError,
    );
    expect(
      () => resolveImDataGameProfile(const ImDataGameProfile(
        gameKey: 'chess',
        scenario: ImDataGameScenario.reliableEvent,
        schema: 'Game.Chess.Move',
      )),
      throwsArgumentError,
    );
    expect(
      () => resolveImDataGameProfile(const ImDataGameProfile(
        gameKey: 'chess',
        scenario: ImDataGameScenario.reliableEvent,
        schema: 'game.chess.move.v1',
        schemaVersion: 0,
      )),
      throwsArgumentError,
    );
    expect(
      () => resolveImDataGameProfile(const ImDataGameProfile(
        gameKey: 'chess',
        scenario: ImDataGameScenario.reliableEvent,
        schema: 'game.chess.move.v1',
        metadata: <String, String>{imDataGameKeyMetadataKey: 'override'},
      )),
      throwsArgumentError,
    );
    expect(
      () => resolveImDataGameProfile(const ImDataGameProfile(
        gameKey: 'chess',
        scenario: ImDataGameScenario.reliableEvent,
        schema: 'game.chess.move.v1',
        mode: 'direct',
      )),
      throwsArgumentError,
    );
  });

  test('builds uniform game data envelopes', () {
    final envelope = createImGameDataEnvelope(
      const ImDataGameProfile(
        gameKey: 'chess',
        scenario: ImDataGameScenario.reliableEvent,
        schema: 'game.chess.move.v1',
        schemaVersion: 3,
      ),
      <String, dynamic>{'from': 'e2', 'to': 'e4'},
      sentAtMs: '42',
    );
    expect(envelope.toJson(), <String, dynamic>{
      'schema': 'game.chess.move.v1',
      'schemaVersion': 3,
      'gameKey': 'chess',
      'sentAtMs': '42',
      'payload': <String, dynamic>{'from': 'e2', 'to': 'e4'},
    });
    final parsed = parseImGameDataEnvelope(envelope.toJson());
    expect(parsed.schema, 'game.chess.move.v1');
    expect(parsed.schemaVersion, 3);
    expect(parsed.gameKey, 'chess');
    expect(parsed.sentAtMs, '42');
    expect(parsed.payload, <String, dynamic>{'from': 'e2', 'to': 'e4'});
    expect(() => parseImGameDataEnvelope('{}'), throwsArgumentError);
    expect(
      () => parseImGameDataEnvelope(<String, dynamic>{
        'schema': 'game.chess.move.v1',
        'schemaVersion': 1,
        'gameKey': 'chess',
        'sentAtMs': '1',
      }),
      throwsArgumentError,
    );
  });
}
