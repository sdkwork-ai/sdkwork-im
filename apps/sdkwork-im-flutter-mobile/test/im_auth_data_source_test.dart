import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:sdkwork_iam_app_sdk/sdkwork_iam_app_sdk.dart' as iam_sdk;
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';
import 'package:sdkwork_im_flutter_mobile/bootstrap/iam_runtime.dart';
import 'package:sdkwork_im_flutter_mobile_core/sdkwork_im_flutter_mobile_core.dart';

class _CapturedRequest {
  _CapturedRequest(this.method, this.path, this.headers, this.body);

  final String method;
  final String path;
  final Map<String, String> headers;
  final Map<String, dynamic> body;
}

void main() {
  test('ImIamAuthDataSource signs in and signs out through the IAM app API',
      () async {
    final requests = <_CapturedRequest>[];
    final server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
    final subscription = server.listen((request) async {
      final rawBody = await utf8.decoder.bind(request).join();
      Map<String, dynamic> body = <String, dynamic>{};
      if (rawBody.isNotEmpty) {
        final decoded = jsonDecode(rawBody);
        if (decoded is Map) body = Map<String, dynamic>.from(decoded);
      }
      final capturedHeaders = <String, String>{};
      request.headers.forEach((name, values) {
        capturedHeaders[name.toLowerCase()] = values.join(',');
      });
      requests.add(
        _CapturedRequest(
          request.method,
          request.uri.path,
          capturedHeaders,
          body,
        ),
      );
      request.response.headers.contentType = ContentType.json;
      if (request.uri.path == '/app/v3/api/auth/sessions') {
        request.response.write(jsonEncode(<String, dynamic>{
          'code': 0,
          'data': <String, dynamic>{
            'accessToken': 'im-access-token',
            'authToken': 'im-auth-token',
            'refreshToken': 'im-refresh-token',
            'context': <String, dynamic>{
              'sessionId': 'session-1',
              'loginScope': 'TENANT',
            },
            'user': <String, dynamic>{
              'id': 'user-1',
              'tenantId': '100001',
            },
          },
          'traceId': 'trace-login',
        }));
      } else if (request.uri.path ==
          '/app/v3/api/auth/sessions/current/logout') {
        request.response.write(jsonEncode(<String, dynamic>{
          'code': 0,
          'data': <String, dynamic>{'accepted': true},
          'traceId': 'trace-logout',
        }));
      } else {
        request.response.statusCode = HttpStatus.notFound;
        request.response.write(jsonEncode(<String, dynamic>{
          'code': 40400,
          'detail': 'not found',
        }));
      }
      await request.response.close();
    });
    try {
      final client = iam_sdk.SdkworkAppClient.withBaseUrl(
        baseUrl: 'http://127.0.0.1:${server.port}',
      );
      final runtime = ImIamRuntime(
        baseUrl: 'http://127.0.0.1:${server.port}',
        bootstrapAccessToken: 'public-app-token',
        client: client,
      );
      ImAppSession? savedSession;
      var cleared = false;
      final dataSource = ImIamAuthDataSource(
        runtime: runtime,
        persistSession: (session) async => savedSession = session,
        clearSession: () async => cleared = true,
      );

      final result = await dataSource.signInWithPassword(
        password: 'secret',
        username: 'alice',
        accountType: 'personal',
      );

      expect(result, isA<IamFlutterMobileLoginSessionResult>());
      final session = (result as IamFlutterMobileLoginSessionResult).session;
      expect(session.userId, 'user-1');
      expect(session.tenantId, '100001');
      expect(savedSession?.accessToken, 'im-access-token');
      expect(savedSession?.authToken, 'im-auth-token');
      expect(savedSession?.organizationId, '0');
      expect(savedSession?.loginScope, 'TENANT');
      expect(runtime.currentSession?.userId, 'user-1');

      expect(requests, hasLength(1));
      expect(requests.first.method, 'POST');
      expect(requests.first.path, '/app/v3/api/auth/sessions');
      expect(requests.first.headers['access-token'], 'public-app-token');
      expect(requests.first.headers.containsKey('authorization'), isFalse);
      expect(requests.first.body['username'], 'alice');
      expect(requests.first.body['password'], 'secret');
      expect(requests.first.body['loginScope'], 'TENANT');

      await dataSource.signOut();
      expect(cleared, isTrue);
      expect(runtime.currentSession, isNull);
      expect(requests, hasLength(2));
      expect(requests.last.path, '/app/v3/api/auth/sessions/current/logout');
      expect(requests.last.body['refreshToken'], 'im-refresh-token');
    } finally {
      await subscription.cancel();
      await server.close(force: true);
    }
  });
}
