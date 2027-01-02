import 'dart:async';
import 'dart:convert';

import 'package:sdkwork_iam_app_sdk/sdkwork_iam_app_sdk.dart' as iam_sdk;
import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';

import 'app_auth.dart';
import 'environment.dart';

/// Error surfaced to the auth UI. Its [toString] is already user-facing copy,
/// because the shared IAM controller stores the thrown error string verbatim.
class ImIamAuthException implements Exception {
  const ImIamAuthException(this.message);

  final String message;

  @override
  String toString() => message;
}

/// Converts an IAM dual-token session into the IM app session shape.
///
/// A personal (TENANT) IAM login carries organization id `0` or none; both are
/// normalized to the platform sentinel `'0'`, never to a real organization.
ImAppSession imAppSessionFromIamSession(IamFlutterMobileAuthSession session) {
  final accessToken = session.accessToken?.trim() ?? '';
  final authToken = session.authToken?.trim() ?? '';
  final userId = session.userId?.trim() ?? '';
  final tenantId = session.tenantId?.trim() ?? '';
  final rawOrganizationId = session.organizationId?.trim() ?? '';
  final loginScope = session.loginScope?.trim() ?? '';
  if (accessToken.isEmpty || authToken.isEmpty || userId.isEmpty || tenantId.isEmpty) {
    throw const FormatException(
      'The IAM response did not contain a complete dual-token session.',
    );
  }
  final organizationId = rawOrganizationId.isEmpty
      ? '0'
      : rawOrganizationId;
  if (organizationId != '0' &&
      loginScope.isNotEmpty &&
      loginScope != 'ORGANIZATION') {
    throw const FormatException(
      'The IAM session organization scope is inconsistent.',
    );
  }
  if (organizationId == '0' &&
      loginScope.isNotEmpty &&
      loginScope != 'TENANT') {
    throw const FormatException(
      'The IAM session tenant scope is inconsistent.',
    );
  }
  return ImAppSession(
    accessToken: accessToken,
    authToken: authToken,
    tenantId: tenantId,
    organizationId: organizationId,
    userId: userId,
    refreshToken: session.refreshToken?.trim() ?? '',
    sessionId: session.sessionId?.trim() ?? '',
    loginScope: loginScope.isEmpty
        ? (organizationId == '0' ? 'TENANT' : 'ORGANIZATION')
        : loginScope,
  );
}

List<String>? _stringList(Object? value) {
  if (value is! List) return null;
  return value
      .map((item) => item?.toString().trim())
      .whereType<String>()
      .where((item) => item.isNotEmpty)
      .toList(growable: false);
}

bool? _readBool(Map<String, dynamic>? source, String key) {
  final value = source?[key];
  return value is bool ? value : null;
}

/// Maps the IAM runtime and verification-policy documents into the auth
/// capability's host policy model.
IamFlutterMobileAuthRuntimeConfig mapImIamAuthRuntimeConfig({
  Map<String, dynamic>? runtimeData,
  Map<String, dynamic>? verificationData,
}) {
  if (runtimeData == null && verificationData == null) {
    return const IamFlutterMobileAuthRuntimeConfig();
  }
  final authMap = runtimeData?['auth'] is Map
      ? Map<String, dynamic>.from(runtimeData!['auth'] as Map)
      : const <String, dynamic>{};
  final scopeMap = runtimeData?['accountScopePolicy'] is Map
      ? Map<String, dynamic>.from(runtimeData!['accountScopePolicy'] as Map)
      : (authMap['accountScopePolicy'] is Map
          ? Map<String, dynamic>.from(
              authMap['accountScopePolicy'] as Map,
            )
          : null);
  final verificationMap = verificationData ??
      (authMap['verificationPolicy'] is Map
          ? Map<String, dynamic>.from(authMap['verificationPolicy'] as Map)
          : null);

  final supportsLocalCredentials =
      _readBool(authMap, 'supportsLocalCredentials') ?? true;
  final emailCodeLoginEnabled =
      _readBool(verificationMap, 'emailCodeLoginEnabled') ?? false;
  final phoneCodeLoginEnabled =
      _readBool(verificationMap, 'phoneCodeLoginEnabled') ?? false;

  final loginMethods = <String>[
    if (supportsLocalCredentials) 'password',
    if (emailCodeLoginEnabled) 'emailCode',
    if (phoneCodeLoginEnabled) 'phoneCode',
  ];

  final registrationEnabled = (_readBool(authMap, 'registrationEnabled') ??
          supportsLocalCredentials) &&
      (_readBool(verificationData, 'registrationEnabled') ?? true);
  final declaredRegisterMethods = _stringList(authMap['registerMethods']);
  final List<String> registerMethods = registrationEnabled
      ? (declaredRegisterMethods == null || declaredRegisterMethods.isEmpty
          ? const <String>['username', 'email', 'phone']
          : declaredRegisterMethods)
      : const <String>[];

  final declaredRecoveryMethods = _stringList(authMap['recoveryMethods']);
  final List<String> recoveryMethods = supportsLocalCredentials
      ? (declaredRecoveryMethods == null || declaredRecoveryMethods.isEmpty
          ? const <String>['email', 'phone']
          : declaredRecoveryMethods)
      : const <String>[];

  return IamFlutterMobileAuthRuntimeConfig(
    loginMethods: loginMethods,
    registerMethods: registerMethods,
    recoveryMethods: recoveryMethods,
    oauthLoginEnabled: _readBool(authMap, 'oauthLoginEnabled') ?? false,
    personalLoginEnabled: _readBool(scopeMap, 'personalLoginEnabled'),
    enterpriseLoginEnabled: _readBool(scopeMap, 'enterpriseLoginEnabled'),
    personalRegistrationEnabled:
        _readBool(scopeMap, 'personalRegistrationEnabled'),
    enterpriseRegistrationEnabled:
        _readBool(scopeMap, 'enterpriseRegistrationEnabled'),
    verificationPolicy: IamFlutterMobileAuthVerificationPolicy(
      emailCodeLoginEnabled:
          _readBool(verificationMap, 'emailCodeLoginEnabled'),
      phoneCodeLoginEnabled:
          _readBool(verificationMap, 'phoneCodeLoginEnabled'),
      emailRegistrationVerificationRequired: _readBool(
        verificationMap,
        'emailRegistrationVerificationRequired',
      ),
      phoneRegistrationVerificationRequired: _readBool(
        verificationMap,
        'phoneRegistrationVerificationRequired',
      ),
    ),
  );
}

/// Process-wide IAM client runtime for the IM Flutter app.
///
/// The public application access token (the credential-entry bootstrap token)
/// is distinct from a user session. Credential-entry endpoints require the
/// bootstrap token in `Access-Token`; authenticated IM requests use the IAM
/// dual-token pair returned by the session endpoint.
class ImIamRuntime {
  ImIamRuntime({
    required this.baseUrl,
    required this.bootstrapAccessToken,
    iam_sdk.SdkworkAppClient? client,
    ImAppSession? initialSession,
  })  : client = client ??
            iam_sdk.SdkworkAppClient.withBaseUrl(baseUrl: baseUrl),
        _currentSession = initialSession {
    _applyTokens(initialSession);
  }

  static ImIamRuntime? _instance;

  /// The process runtime, lazily created from the generated build config so a
  /// widget test or a secondary entrypoint never sees an uninitialized state.
  static ImIamRuntime get instance => _instance ??= createFromEnvironment();

  static ImIamRuntime createFromEnvironment({
    ImAppSession? initialSession,
  }) {
    final env = resolveEnvironment();
    final normalizedBaseUrl =
        env.iamAppApiBaseUrl.trim().replaceFirst(RegExp(r'/+$'), '');
    if (normalizedBaseUrl.isEmpty) {
      throw StateError(
        'SDKWORK_IAM_APP_API_BASE_URL is not configured for this build.',
      );
    }
    return ImIamRuntime(
      baseUrl: normalizedBaseUrl,
      bootstrapAccessToken: env.accessToken,
      initialSession: initialSession ?? loadAppSession(),
    );
  }

  final String baseUrl;
  final String bootstrapAccessToken;
  final iam_sdk.SdkworkAppClient client;
  ImAppSession? _currentSession;

  ImAppSession? get currentSession => _currentSession;

  /// Registers the bootstrapped runtime instance.
  static ImIamRuntime setInstance(ImIamRuntime runtime) =>
      _instance = runtime;

  /// Sets the active session and points the IAM client at its dual tokens.
  void applySession(ImAppSession? session) {
    _currentSession = session;
    _applyTokens(session);
  }

  void _applyTokens(ImAppSession? session) {
    if (session != null && session.isComplete) {
      client.setAccessToken(session.accessToken);
      client.setAuthToken(session.authToken);
      return;
    }
    client.setAccessToken(bootstrapAccessToken);
    client.setAuthToken('');
  }

  /// Reads the public auth policy; a failed request falls back to the safe
  /// password-only policy so the sign-in screen remains reachable.
  Future<IamFlutterMobileAuthRuntimeConfig> fetchAuthRuntimeConfig() async {
    final previous = _currentSession;
    _applyTokens(null);
    try {
      Future<Object?> safeRequest(Future<Object?> request) async {
        try {
          return await request.timeout(const Duration(seconds: 10));
        } catch (_) {
          return null;
        }
      }

      final results = await Future.wait<Object?>(<Future<Object?>>[
        safeRequest(client.system.iamRuntimeRetrieve()),
        safeRequest(client.system.iamVerificationPolicyRetrieve()),
      ]);
      Map<String, dynamic>? runtimeData;
      Map<String, dynamic>? verificationData;
      final runtimeResponse = results.isNotEmpty ? results[0] : null;
      final verificationResponse = results.length > 1 ? results[1] : null;
      if (runtimeResponse is iam_sdk.SdkWorkResourceResponse &&
          runtimeResponse.data is Map) {
        runtimeData = Map<String, dynamic>.from(runtimeResponse.data as Map);
      }
      if (verificationResponse is iam_sdk.SdkWorkResourceResponse &&
          verificationResponse.data is Map) {
        verificationData = Map<String, dynamic>.from(
          verificationResponse.data as Map,
        );
      }
      return mapImIamAuthRuntimeConfig(
        runtimeData: runtimeData,
        verificationData: verificationData,
      );
    } catch (_) {
      return const IamFlutterMobileAuthRuntimeConfig();
    } finally {
      _applyTokens(previous);
    }
  }
}

Future<ImIamRuntime> createIamRuntime({ImAppSession? initialSession}) async {
  final runtime = ImIamRuntime.createFromEnvironment(
    initialSession: initialSession,
  );
  return ImIamRuntime.setInstance(runtime);
}

/// IAM app-api data source for the shared Flutter auth capability.
///
/// It implements the platform data ports so the IM app reuses the IAM
/// controller, validation and token semantics instead of maintaining a local
/// credential form.
class ImIamAuthDataSource
    implements
        IamFlutterMobileAuthDataSource,
        IamFlutterMobileAuthExtendedDataSource {
  ImIamAuthDataSource({
    ImIamRuntime? runtime,
    Future<void> Function(ImAppSession session)? persistSession,
    Future<void> Function()? clearSession,
    ImAppSession? initialSession,
  })  : _runtime = runtime ?? ImIamRuntime.instance,
        _persistSession = persistSession ?? saveAppSession,
        _clearSession = clearSession ?? clearAppSession {
    if (initialSession != null && runtime == null) {
      _runtime.applySession(initialSession);
    }
  }

  final ImIamRuntime _runtime;
  final Future<void> Function(ImAppSession session) _persistSession;
  final Future<void> Function() _clearSession;

  iam_sdk.SdkworkAppClient get _client => _runtime.client;

  String get _bootstrapAccessToken => _runtime.bootstrapAccessToken;

  @override
  IamFlutterMobileAuthSession? get currentSession {
    final ImAppSession? session = _runtime.currentSession;
    if (session == null || !session.isComplete) return null;
    return IamFlutterMobileAuthSession(
      accessToken: session.accessToken,
      authToken: session.authToken,
      refreshToken:
          session.refreshToken.isEmpty ? null : session.refreshToken,
      sessionId: session.sessionId.isEmpty ? null : session.sessionId,
      userId: session.userId,
      tenantId: session.tenantId,
      organizationId:
          session.organizationId == '0' ? null : session.organizationId,
      loginScope: session.loginScope.isEmpty
          ? (session.organizationId == '0' ? 'TENANT' : 'ORGANIZATION')
          : session.loginScope,
    );
  }

  @override
  Future<IamFlutterMobileLoginResult> signInWithPassword({
    required String password,
    required String username,
    String? accountType,
  }) async {
    final data = await _credentialEntry(
      () => _client.auth.sessionsCreate(
        iam_sdk.AppbaseSessionCreateCommand(
          password: password,
          username: username,
          loginScope: _loginScopeForAccountType(accountType),
        ),
      ),
      fallbackError: 'Incorrect account or password.',
    );
    return await _loginResult(data);
  }

  @override
  Future<IamFlutterMobileLoginResult> signInWithCode({
    required String account,
    required String code,
    String? accountType,
  }) async {
    final target = account.trim();
    final isEmail = target.contains('@');
    final data = await _credentialEntry(
      () => _client.auth.sessionsCreate(
        iam_sdk.AppbaseSessionCreateCommand(
          grantType: isEmail ? 'email_code' : 'phone_code',
          email: isEmail ? target : null,
          phone: isEmail ? null : target,
          code: code.trim(),
          loginScope: _loginScopeForAccountType(accountType),
        ),
      ),
      fallbackError: 'The verification code is invalid or has expired.',
    );
    return await _loginResult(data);
  }

  @override
  Future<IamFlutterMobileLoginResult> register(
    IamFlutterMobileRegisterDraft draft,
  ) async {
    final data = await _credentialEntry(
      () => _client.auth.registrationsCreate(<String, dynamic>{
        'username': draft.account.trim(),
        'password': draft.password,
        'confirmPassword': draft.confirmPassword,
        if (draft.accountType != null) 'accountType': draft.accountType,
        if (draft.accountType == 'enterprise')
          'organizationName': draft.organizationName.trim(),
        if (draft.code.trim().isNotEmpty) ...<String, dynamic>{
          if (draft.channel != null) 'channel': draft.channel,
          'verificationCode': draft.code.trim(),
        },
      }),
      fallbackError: 'Unable to create the account. Check the details and try again.',
    );
    return await _loginResult(data);
  }

  @override
  Future<void> requestVerificationCode({
    required String account,
    required IamFlutterMobileVerificationScene scene,
  }) async {
    final target = account.trim();
    try {
      await _credentialEntry(
        () => _client.auth.verificationCodeRequestsCreate(<String, dynamic>{
          'account': target,
          'target': target,
          'scene': scene.wireName,
        }),
        fallbackError: 'Unable to send the verification code.',
      );
    } on ImIamAuthException {
      rethrow;
    } catch (_) {
      throw const ImIamAuthException('Unable to send the verification code.');
    }
  }

  @override
  Future<IamFlutterMobileAuthSession> selectLoginContext(
    Map<String, String> body,
  ) async {
    final continuationToken = body['continuationToken']?.trim() ?? '';
    if (continuationToken.isEmpty) {
      throw const ImIamAuthException(
        'This login request expired. Sign in again.',
      );
    }
    final data = await _credentialEntry(
      () => body['loginScope'] == 'ORGANIZATION'
          ? _client.auth.sessionsOrganizationSelectionCreate(body)
          : _client.auth.sessionsLoginContextSelectionCreate(body),
      fallbackError: 'Unable to continue with the selected account.',
    );
    final challenge = parseIamLoginContextSelectionChallenge(data);
    if (challenge != null) {
      throw const ImIamAuthException(
        'The account still requires a context selection.',
      );
    }
    return _commit(data);
  }

  @override
  Future<void> requestPasswordResetCode(String account) async {
    try {
      await _credentialEntry(
        () => _client.auth.passwordResetRequestsCreate(<String, dynamic>{
          'account': account.trim(),
        }),
        fallbackError: 'Unable to send the password reset code.',
      );
    } on ImIamAuthException {
      rethrow;
    } catch (_) {
      throw const ImIamAuthException('Unable to send the password reset code.');
    }
  }

  @override
  Future<void> resetPassword(IamFlutterMobileAuthResetDraft draft) async {
    await _credentialEntry(
      () => _client.auth.passwordResetsCreate(<String, dynamic>{
        'account': draft.account.trim(),
        'code': draft.code.trim(),
        'confirmPassword': draft.confirmPassword,
        'newPassword': draft.newPassword,
      }),
      fallbackError: 'Unable to reset the password. Check the code and try again.',
    );
  }

  @override
  Future<void> signOut() async {
    final ImAppSession? session = _runtime.currentSession;
    try {
      if (session != null &&
          session.refreshToken.trim().isNotEmpty) {
        await _client.auth.sessionsCurrentLogout(
          iam_sdk.SessionsCurrentLogoutRequest(
            refreshToken: session.refreshToken.trim(),
          ),
        );
      } else {
        await _client.auth.sessionsCurrentDelete();
      }
    } catch (_) {
      // Local credentials are cleared even when server-side revocation fails.
    }
    await _clearLocalSession();
  }

  Future<void> _clearLocalSession() async {
    await _clearSession();
    _runtime.applySession(null);
  }

  String? _loginScopeForAccountType(String? accountType) {
    switch (accountType?.trim().toLowerCase()) {
      case 'enterprise':
        return 'ORGANIZATION';
      case 'personal':
        return 'TENANT';
      default:
        return null;
    }
  }

  Future<IamFlutterMobileLoginResult> _loginResult(
    Map<String, dynamic> data,
  ) async {
    final challenge = parseIamLoginContextSelectionChallenge(data);
    if (challenge != null) {
      return IamFlutterMobileLoginContextSelectionRequiredResult(challenge);
    }
    final session = await _commit(data);
    return IamFlutterMobileLoginSessionResult(session);
  }

  Future<IamFlutterMobileAuthSession> _commit(
    Map<String, dynamic> data,
  ) async {
    final session = parseIamFlutterMobileAuthSession(data);
    final ImAppSession imSession;
    try {
      imSession = imAppSessionFromIamSession(session);
    } on FormatException catch (error) {
      throw ImIamAuthException(error.message);
    }
    await _persistSession(imSession);
    _runtime.applySession(imSession);
    return session;
  }

  Future<Map<String, dynamic>> _credentialEntry(
    Future<iam_sdk.SdkWorkResourceResponse?> Function() request, {
    required String fallbackError,
  }) async {
    final previous = _runtime.currentSession;
    _client.setAccessToken(_bootstrapAccessToken);
    _client.setAuthToken('');
    try {
      final response = await request().timeout(const Duration(seconds: 20));
      final Object? data = response?.data;
      if (data is! Map) {
        throw const ImIamAuthException(
          'The authentication service returned an empty response.',
        );
      }
      return Map<String, dynamic>.from(data);
    } catch (error) {
      _runtime.applySession(previous);
      if (error is ImIamAuthException) rethrow;
      throw ImIamAuthException(_friendlyError(error, fallbackError));
    }
  }

  static String _friendlyError(Object error, String fallback) {
    final raw = error.toString();
    final detail = _problemDetail(raw);
    if (detail != null) return detail;
    if (raw.contains('SocketException') ||
        raw.contains('Failed host lookup') ||
        raw.contains('Connection refused') ||
        raw.contains('TimeoutException')) {
      return 'Unable to reach the server. Check your connection and try again.';
    }
    if (raw.contains('HTTP 401')) return 'Incorrect account or password.';
    if (raw.contains('HTTP 403')) return fallback;
    if (raw.contains('HTTP 5')) {
      return 'The authentication service is temporarily unavailable.';
    }
    return fallback;
  }

  static String? _problemDetail(String raw) {
    final colon = raw.indexOf(':');
    if (colon < 0 || colon + 1 >= raw.length) return null;
    final bodyStart = raw.indexOf('{', colon);
    if (bodyStart < 0) return null;
    try {
      final decoded = jsonDecode(raw.substring(bodyStart));
      if (decoded is! Map) return null;
      final detail = decoded['detail']?.toString().trim();
      if (detail != null && detail.isNotEmpty && detail.length <= 240) {
        return detail;
      }
    } catch (_) {
      return null;
    }
    return null;
  }
}
