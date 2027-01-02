import 'package:flutter/material.dart';
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';

import 'im_auth_shell.dart';

/// IM-branded composition of the reusable SDKWork IAM minimal auth flow.
///
/// The package owns all sign-in, registration, password-recovery and
/// personal/enterprise context-selection screens; IM supplies only its
/// product branding and binds the authenticated session to its SDK clients.
class ImAuthFlow extends StatelessWidget {
  const ImAuthFlow({
    super.key,
    required this.controller,
    required this.runtimeConfig,
    this.onSignedIn,
  });

  final IamFlutterMobileAuthController controller;
  final IamFlutterMobileAuthRuntimeConfig runtimeConfig;
  final ValueChanged<IamFlutterMobileAuthSession>? onSignedIn;

  @override
  Widget build(BuildContext context) {
    return IamMinimalAuthFlow(
      controller: controller,
      runtimeConfig: runtimeConfig,
      branding: imAuthMinimalBranding,
      onSignedIn: onSignedIn,
    );
  }
}
