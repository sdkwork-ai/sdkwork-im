import 'dart:async';

import 'package:flutter/material.dart';
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';
import 'package:sdkwork_im_flutter_mobile_contacts/sdkwork_im_flutter_mobile_contacts.dart';

import 'auth/im_auth_screens.dart';
import 'auth/im_auth_shell.dart';
import 'bootstrap/app_auth.dart';
import 'bootstrap/iam_runtime.dart';
import 'bootstrap/sdk_clients.dart';
import 'chat/chat_home.dart';
import 'contacts/contacts_home.dart';
import 'demo/demo_home.dart';
import 'generated/env_config.dart';

enum _AuthStage { login, register, forgotPassword, contextSelection }

/// Root auth gate for the IM Flutter app.
///
/// Signed-out users are authenticated directly against SDKWork IAM through the
/// shared `sdkwork_iam_flutter_mobile_auth` capability package; no external
/// Appbase browser hop and no developer-token form exist in the product path.
class AppAuthGate extends StatefulWidget {
  const AppAuthGate({
    super.key,
    this.authController,
    this.runtimeConfig,
    this.loadRuntimeConfig,
    this.initialSession,
  });

  /// Test/composition override; when absent the gate builds the IAM-backed
  /// controller from the process runtime.
  final IamFlutterMobileAuthController? authController;

  /// Pre-resolved runtime policy (tests and embedded hosts).
  final IamFlutterMobileAuthRuntimeConfig? runtimeConfig;

  /// Lazy runtime-policy loader; defaults to the IAM app-api runtime endpoints.
  final Future<IamFlutterMobileAuthRuntimeConfig> Function()? loadRuntimeConfig;

  /// Pre-resolved session used by tests.
  final ImAppSession? initialSession;

  @override
  State<AppAuthGate> createState() => _AppAuthGateState();
}

class _AppAuthGateState extends State<AppAuthGate> {
  late final IamFlutterMobileAuthController _authController;
  late final void Function() _unsubscribeAuth;
  late IamFlutterMobileAuthRuntimeConfig _runtimeConfig;
  ImAppSession? _session;
  _AuthStage _stage = _AuthStage.login;
  bool _completingSignIn = false;

  @override
  void initState() {
    super.initState();
    _session = widget.initialSession ?? loadAppSession();
    _runtimeConfig =
        widget.runtimeConfig ?? const IamFlutterMobileAuthRuntimeConfig();
    _authController = widget.authController ??
        IamFlutterMobileAuthController(
          service: IamFlutterMobileAuthService(
            dataSource: ImIamAuthDataSource(),
          ),
        );
    _unsubscribeAuth = _authController.addListener(_handleAuthStateChanged);
    if (widget.runtimeConfig == null) {
      final loader =
          widget.loadRuntimeConfig ?? ImIamRuntime.instance.fetchAuthRuntimeConfig;
      unawaited(
        loader().then((config) {
          if (!mounted) return;
          setState(() => _runtimeConfig = config);
        }).catchError((Object _) {}),
      );
    }
  }

  @override
  void dispose() {
    _unsubscribeAuth();
    super.dispose();
  }

  void _handleAuthStateChanged(IamFlutterMobileAuthState state) {
    if (!mounted) return;
    if (state.status == IamFlutterMobileAuthStatus.selectingContext &&
        state.challenge != null) {
      setState(() => _stage = _AuthStage.contextSelection);
      return;
    }
    if (state.authenticated && state.session != null) {
      unawaited(_completeSignIn(state.session!));
      return;
    }
    setState(() {});
  }

  Future<void> _completeSignIn(IamFlutterMobileAuthSession iamSession) async {
    if (_completingSignIn) return;
    _completingSignIn = true;
    try {
      final ImAppSession imSession;
      try {
        imSession = imAppSessionFromIamSession(iamSession);
      } on FormatException {
        _completingSignIn = false;
        return;
      }
      await resetSdkClients();
      createSdkClients(session: imSession);
      if (!mounted) return;
      setState(() {
        _session = imSession;
        _stage = _AuthStage.login;
      });
    } finally {
      _completingSignIn = false;
    }
  }

  Future<void> _handleSignOut() async {
    try {
      await _authController.signOut();
    } catch (_) {
      // Clearing the local session below is still required.
    }
    await resetSdkClients();
    if (!mounted) return;
    setState(() {
      _session = null;
      _stage = _AuthStage.login;
    });
  }

  void _showStage(_AuthStage stage) {
    if (_authController.state.submitting) return;
    setState(() => _stage = stage);
  }

  @override
  Widget build(BuildContext context) {
    final session = _session;
    final copy = ImAuthCopy.of(context);
    if (session != null) {
      return Column(
        children: [
          ImSignedInStrip(
            copy: copy,
            userId: session.userId,
            tenantId: session.tenantId,
            organizationId: session.organizationId,
            onSignOut: _handleSignOut,
          ),
          Expanded(
            child: _HomeTabs(
              session: session,
              onSignOut: _handleSignOut,
            ),
          ),
        ],
      );
    }

    return ImAuthFrame(
      copy: copy,
      child: AnimatedSwitcher(
        duration: const Duration(milliseconds: 220),
        switchInCurve: Curves.easeOutCubic,
        switchOutCurve: Curves.easeInCubic,
        child: KeyedSubtree(
          key: ValueKey<_AuthStage>(_stage),
          child: _buildStage(context, copy),
        ),
      ),
    );
  }

  Widget _buildStage(BuildContext context, ImAuthCopy copy) {
    final state = _authController.state;
    switch (_stage) {
      case _AuthStage.register:
        return ImRegisterScreen(
          copy: copy,
          controller: _authController,
          authState: state,
          config: _runtimeConfig,
          onBackToLogin: () => _showStage(_AuthStage.login),
        );
      case _AuthStage.forgotPassword:
        return ImForgotPasswordScreen(
          copy: copy,
          controller: _authController,
          authState: state,
          onReset: () => _showStage(_AuthStage.login),
          onBackToLogin: () => _showStage(_AuthStage.login),
        );
      case _AuthStage.contextSelection:
        return ImContextSelectionScreen(
          copy: copy,
          controller: _authController,
          authState: state,
          onBack: () => _showStage(_AuthStage.login),
        );
      case _AuthStage.login:
        return ImLoginScreen(
          copy: copy,
          controller: _authController,
          authState: state,
          config: _runtimeConfig,
          onOpenRegister: () => _showStage(_AuthStage.register),
          onOpenForgotPassword: () => _showStage(_AuthStage.forgotPassword),
        );
    }
  }
}

/// Bottom navigation between the capability surfaces the root hosts.
///
/// Both surfaces stay mounted so the chat realtime subscription and the
/// contacts window survive tab switches; the chat package and the contacts
/// package each keep their own state and never depend on each other.
class _HomeTabs extends StatefulWidget {
  const _HomeTabs({required this.session, required this.onSignOut});

  final ImAppSession session;

  /// Host-owned sign-out handed to the chat settings surface.
  final Future<void> Function() onSignOut;

  @override
  State<_HomeTabs> createState() => _HomeTabsState();
}

class _HomeTabsState extends State<_HomeTabs> {
  int _selectedIndex = 0;

  @override
  Widget build(BuildContext context) {
    final l10n = ContactsLocalizations.of(context);
    final showDemo = AppEnvConfig.environment != 'production';
    return Scaffold(
      body: IndexedStack(
        index: _selectedIndex,
        children: [
          ChatHome(session: widget.session, onSignOut: widget.onSignOut),
          ContactsHome(session: widget.session),
          if (showDemo) const ImFlutterDemoHome(),
        ],
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _selectedIndex,
        onDestinationSelected: (index) =>
            setState(() => _selectedIndex = index),
        destinations: [
          NavigationDestination(
            icon: const Icon(Icons.chat_bubble_outline),
            selectedIcon: const Icon(Icons.chat_bubble),
            label: l10n.chatTabLabel,
          ),
          NavigationDestination(
            icon: const Icon(Icons.contacts_outlined),
            selectedIcon: const Icon(Icons.contacts),
            label: l10n.contactsTabLabel,
          ),
          if (showDemo)
            const NavigationDestination(
              icon: Icon(Icons.science_outlined),
              selectedIcon: Icon(Icons.science),
              label: 'Demo',
            ),
        ],
      ),
    );
  }
}
