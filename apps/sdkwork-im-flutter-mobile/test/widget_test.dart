import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';
import 'package:sdkwork_im_flutter_mobile/app_auth_gate.dart';

import 'support/fake_iam_auth.dart';

void main() {
  testWidgets('renders IM IAM sign-in shell', (WidgetTester tester) async {
    final controller = IamFlutterMobileAuthController(
      service: IamFlutterMobileAuthService(
        dataSource: FakeImIamAuthDataSource(),
      ),
    );
    await tester.pumpWidget(
      MaterialApp(
        theme: ThemeData(colorSchemeSeed: const Color(0xFF17202A), useMaterial3: true),
        home: AppAuthGate(
          authController: controller,
          runtimeConfig: testAuthConfig(),
        ),
      ),
    );
    await tester.pumpAndSettle();

    expect(find.text('SDKWork IM'), findsOneWidget);
    expect(find.text('Welcome back'), findsOneWidget);
    expect(find.text('Sign in'), findsOneWidget);
  });
}
