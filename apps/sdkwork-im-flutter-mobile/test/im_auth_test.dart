import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';
import 'package:sdkwork_im_flutter_mobile/app_auth_gate.dart';
import 'package:sdkwork_im_flutter_mobile/bootstrap/environment.dart';
import 'package:sdkwork_im_flutter_mobile/bootstrap/iam_runtime.dart';

import 'support/fake_iam_auth.dart';

void main() {
  group('IAM session mapping', () {
    test('maps a personal login onto the platform sentinel organization', () {
      final session = imAppSessionFromIamSession(
        testIamSession(organizationId: null, loginScope: 'TENANT'),
      );
      expect(session.organizationId, '0');
      expect(session.loginScope, 'TENANT');
      expect(session.userId, 'user-1');
      expect(session.tenantId, '100001');
      expect(session.isComplete, isTrue);
    });

    test('keeps an enterprise organization scope', () {
      final session = imAppSessionFromIamSession(
        testIamSession(organizationId: '42', loginScope: 'ORGANIZATION'),
      );
      expect(session.organizationId, '42');
      expect(session.loginScope, 'ORGANIZATION');
    });

    test('rejects an incomplete session', () {
      expect(
        () => imAppSessionFromIamSession(
          const IamFlutterMobileAuthSession(
            accessToken: 'only-access',
            userId: 'user-1',
            tenantId: '100001',
          ),
        ),
        throwsA(isA<FormatException>()),
      );
    });
  });

  group('IAM runtime policy mapping', () {
    test('maps login methods, registration and verification policy', () {
      final config = mapImIamAuthRuntimeConfig(
        runtimeData: <String, dynamic>{
          'auth': <String, dynamic>{
            'supportsLocalCredentials': true,
            'registrationEnabled': true,
            'loginMethods': ['password', 'sessionBridge'],
            'registerMethods': ['username', 'email', 'phone'],
            'recoveryMethods': ['email', 'phone'],
            'oauthLoginEnabled': false,
            'accountScopePolicy': <String, dynamic>{
              'personalLoginEnabled': true,
              'enterpriseLoginEnabled': true,
              'personalRegistrationEnabled': true,
              'enterpriseRegistrationEnabled': false,
            },
          },
        },
        verificationData: <String, dynamic>{
          'emailCodeLoginEnabled': true,
          'phoneCodeLoginEnabled': true,
          'emailRegistrationVerificationRequired': true,
          'phoneRegistrationVerificationRequired': false,
          'registrationEnabled': true,
        },
      );
      expect(config.passwordLoginEnabled, isTrue);
      expect(config.emailCodeLoginEnabled, isTrue);
      expect(config.phoneCodeLoginEnabled, isTrue);
      expect(config.codeLoginEnabled, isTrue);
      expect(config.registerEnabled, isTrue);
      expect(config.registerMethods, ['username', 'email', 'phone']);
      expect(config.recoveryEnabled, isTrue);
      expect(config.enterpriseRegistrationEnabled, isFalse);
      expect(config.enterpriseLoginEnabled, isTrue);
      expect(config.registerVerificationRequired('alice@example.com'), isTrue);
      expect(config.registerVerificationRequired('13800138000'), isFalse);
    });

    test('an absent runtime document falls back to password-only', () {
      final config = mapImIamAuthRuntimeConfig();
      expect(config.passwordLoginEnabled, isTrue);
      expect(config.codeLoginEnabled, isFalse);
      expect(config.registerEnabled, isFalse);
      expect(config.recoveryEnabled, isTrue);
    });
  });

  group('Cloud runtime endpoint resolution', () {
    test('prefers the platform API gateway over the application edge', () {
      expect(
        resolveImHttpApiBaseUrl(
          platformApiGatewayHttpUrl: 'https://api-test.aidaxuesheng.com/',
          applicationPublicHttpUrl: 'https://aidaxuesheng.com',
        ),
        'https://api-test.aidaxuesheng.com',
      );
      expect(
        resolveImHttpApiBaseUrl(
          platformApiGatewayHttpUrl: '',
          applicationPublicHttpUrl: 'http://127.0.0.1:18089/',
        ),
        'http://127.0.0.1:18089',
      );
    });

    test('derives the WebSocket origin only when no explicit value exists', () {
      expect(
        resolveImWebSocketBaseUrl(
          explicitWebSocketUrl: 'wss://api-test.sdkwork.com',
          httpApiBaseUrl: 'https://api-test.aidaxuesheng.com',
        ),
        'wss://api-test.sdkwork.com',
      );
      expect(
        resolveImWebSocketBaseUrl(
          explicitWebSocketUrl: '',
          httpApiBaseUrl: 'https://api-test.aidaxuesheng.com',
        ),
        'wss://api-test.aidaxuesheng.com',
      );
    });

    test('resolves the IAM app-api base with gateway fallback', () {
      expect(
        resolveIamAppApiBaseUrl(
          iamAppApiBaseUrl: 'https://api-test.aidaxuesheng.com',
          platformApiGatewayHttpUrl: 'https://api-test.aidaxuesheng.com',
          applicationPublicHttpUrl: 'https://aidaxuesheng.com',
        ),
        'https://api-test.aidaxuesheng.com',
      );
      expect(
        resolveIamAppApiBaseUrl(
          iamAppApiBaseUrl: '',
          platformApiGatewayHttpUrl: 'https://api-test.aidaxuesheng.com',
          applicationPublicHttpUrl: 'https://aidaxuesheng.com',
        ),
        'https://api-test.aidaxuesheng.com',
      );
    });
  });

  group('IM auth gate', () {
    Future<FakeImIamAuthDataSource> pumpGate(
      WidgetTester tester, {
      FakeImIamAuthDataSource? dataSource,
      IamFlutterMobileAuthRuntimeConfig? config,
    }) async {
      final fake = dataSource ?? FakeImIamAuthDataSource();
      final controller = IamFlutterMobileAuthController(
        service: IamFlutterMobileAuthService(dataSource: fake),
      );
      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData(useMaterial3: true),
          home: AppAuthGate(
            authController: controller,
            runtimeConfig: config ?? testAuthConfig(),
          ),
        ),
      );
      await tester.pumpAndSettle();
      return fake;
    }

    testWidgets('renders the polished IAM sign-in surface', (tester) async {
      await pumpGate(tester);
      expect(find.text('SDKWork IM'), findsOneWidget);
      expect(find.text('Welcome back'), findsOneWidget);
      expect(find.text('Sign in'), findsOneWidget);
      expect(find.text('Forgot password?'), findsOneWidget);
      expect(find.text('Create account'), findsOneWidget);
      expect(
        find.byKey(IamAuthMinimalKeys.loginAccount),
        findsOneWidget,
      );
      expect(
        find.byKey(IamAuthMinimalKeys.loginPassword),
        findsOneWidget,
      );
    });

    testWidgets('validates empty credentials locally', (tester) async {
      final fake = await pumpGate(tester);
      await tester.ensureVisible(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      expect(find.text('Enter your account.'), findsOneWidget);
      expect(fake.calls, isEmpty);
    });

    testWidgets('switches between password and verification-code login',
        (tester) async {
      await pumpGate(tester);
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginMethodEmailCode));
      await tester.pumpAndSettle();
      expect(find.byKey(IamAuthMinimalKeys.loginCode), findsOneWidget);
      expect(find.text('Get code'), findsOneWidget);
      await tester.enterText(
        find.byKey(IamAuthMinimalKeys.loginAccount),
        'alice@example.com',
      );
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginSendCode));
      await tester.pumpAndSettle();
      expect(find.textContaining('Resend in'), findsOneWidget);
    });

    testWidgets('supports enterprise scope and phone verification code login',
        (tester) async {
      final fake = await pumpGate(tester);
      expect(find.byKey(IamAuthMinimalKeys.loginPersonal), findsOneWidget);
      expect(find.byKey(IamAuthMinimalKeys.loginEnterprise), findsOneWidget);
      expect(
          find.byKey(IamAuthMinimalKeys.loginMethodPhoneCode), findsOneWidget);

      await tester.tap(find.byKey(IamAuthMinimalKeys.loginEnterprise));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginMethodPhoneCode));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(IamAuthMinimalKeys.loginAccount),
        '13800138000',
      );
      await tester.ensureVisible(
        find.byKey(IamAuthMinimalKeys.loginSendCode),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginSendCode));
      await tester.pumpAndSettle();
      expect(fake.calls.last['action'], 'sendCode');

      fake.nextCodeResult =
          const IamFlutterMobileLoginContextSelectionRequiredResult(
        IamLoginContextSelectionChallenge(
          challengeType: 'LOGIN_CONTEXT_SELECTION',
          continuationToken: 'token',
          organizations: <IamLoginContextOrganizationChoice>[],
        ),
      );
      await tester.enterText(
        find.byKey(IamAuthMinimalKeys.loginCode),
        '123456',
      );
      await tester.ensureVisible(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      expect(fake.calls.last['action'], 'code');
      expect(fake.calls.last['account'], '13800138000');
      expect(fake.calls.last['accountType'], 'enterprise');
      expect(find.text('Choose how to continue'), findsOneWidget);
    });

    testWidgets('navigates to registration and password reset', (tester) async {
      await pumpGate(tester);
      await tester.ensureVisible(find.byKey(IamAuthMinimalKeys.openRegister));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.openRegister));
      await tester.pumpAndSettle();
      expect(find.text('Create account'), findsWidgets);
      expect(
        find.byKey(IamAuthMinimalKeys.registerAccount),
        findsOneWidget,
      );

      await tester.ensureVisible(find.text('Back to sign in'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Back to sign in'));
      await tester.pumpAndSettle();
      expect(find.text('Welcome back'), findsOneWidget);

      await tester.ensureVisible(
        find.byKey(IamAuthMinimalKeys.openForgotPassword),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.openForgotPassword));
      await tester.pumpAndSettle();
      expect(find.text('Reset password'), findsOneWidget);
      expect(
        find.byKey(IamAuthMinimalKeys.forgotAccount),
        findsOneWidget,
      );
    });

    testWidgets('shows explicit context selection when IAM requires a choice',
        (tester) async {
      final fake = FakeImIamAuthDataSource()
        ..nextPasswordResult =
            const IamFlutterMobileLoginContextSelectionRequiredResult(
          IamLoginContextSelectionChallenge(
            challengeType: 'LOGIN_CONTEXT_SELECTION',
            continuationToken: 'continuation-token',
            personalDisplayName: 'Alice Personal',
            organizations: <IamLoginContextOrganizationChoice>[
              IamLoginContextOrganizationChoice(
                organizationId: '42',
                name: 'Acme Corp',
                membershipKind: 'owner',
                verificationStatus: 'verified',
              ),
            ],
          ),
        );
      await pumpGate(tester, dataSource: fake);
      await tester.enterText(
        find.byKey(IamAuthMinimalKeys.loginAccount),
        'alice',
      );
      await tester.enterText(
        find.byKey(IamAuthMinimalKeys.loginPassword),
        'secret',
      );
      await tester.ensureVisible(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      expect(find.text('Choose how to continue'), findsOneWidget);
      expect(find.text('Alice Personal'), findsWidgets);
      expect(find.text('Acme Corp'), findsOneWidget);
      expect(
        find.byKey(IamAuthMinimalKeys.contextOrganization('42')),
        findsOneWidget,
      );
    });

    testWidgets('submits password login with the selected account type',
        (tester) async {
      final fake = FakeImIamAuthDataSource();
      final controller = IamFlutterMobileAuthController(
        service: IamFlutterMobileAuthService(dataSource: fake),
      );
      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData(useMaterial3: true),
          home: AppAuthGate(
            authController: controller,
            runtimeConfig: testAuthConfig(),
          ),
        ),
      );
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(IamAuthMinimalKeys.loginAccount),
        'alice',
      );
      await tester.enterText(
        find.byKey(IamAuthMinimalKeys.loginPassword),
        'secret',
      );
      // Simulate a context-free login challenge path without constructing the
      // full chat surface in the test: verify the controller receives the
      // request and records the selected account type.
      fake.nextPasswordResult =
          const IamFlutterMobileLoginContextSelectionRequiredResult(
        IamLoginContextSelectionChallenge(
          challengeType: 'LOGIN_CONTEXT_SELECTION',
          continuationToken: 'token',
          organizations: <IamLoginContextOrganizationChoice>[],
        ),
      );
      await tester.ensureVisible(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(IamAuthMinimalKeys.loginSubmit));
      await tester.pumpAndSettle();
      expect(fake.calls, hasLength(1));
      expect(fake.calls.first['username'], 'alice');
      expect(fake.calls.first['password'], 'secret');
      expect(fake.calls.first['accountType'], 'personal');
    });
  });
}
