import 'package:sdkwork_iam_flutter_mobile_auth/sdkwork_iam_flutter_mobile_auth.dart';

IamFlutterMobileAuthSession testIamSession({
  String userId = 'user-1',
  String tenantId = '100001',
  String? organizationId,
  String? loginScope = 'TENANT',
}) {
  return IamFlutterMobileAuthSession(
    accessToken: 'im-access-token',
    authToken: 'im-auth-token',
    refreshToken: 'im-refresh-token',
    sessionId: 'session-1',
    userId: userId,
    tenantId: tenantId,
    organizationId: organizationId,
    loginScope: loginScope,
  );
}

IamFlutterMobileAuthRuntimeConfig testAuthConfig({
  List<String>? loginMethods,
  List<String>? registerMethods,
  List<String>? recoveryMethods,
  bool? personalLoginEnabled,
  bool? enterpriseLoginEnabled,
}) {
  return IamFlutterMobileAuthRuntimeConfig(
    loginMethods: loginMethods ??
        const <String>['password', 'emailCode', 'phoneCode'],
    registerMethods:
        registerMethods ?? const <String>['username', 'email', 'phone'],
    recoveryMethods: recoveryMethods ?? const <String>['email', 'phone'],
    personalLoginEnabled: personalLoginEnabled ?? true,
    enterpriseLoginEnabled: enterpriseLoginEnabled ?? true,
    verificationPolicy: const IamFlutterMobileAuthVerificationPolicy(
      emailCodeLoginEnabled: true,
      phoneCodeLoginEnabled: true,
      emailRegistrationVerificationRequired: false,
      phoneRegistrationVerificationRequired: false,
    ),
  );
}

class FakeImIamAuthDataSource
    implements
        IamFlutterMobileAuthDataSource,
        IamFlutterMobileAuthExtendedDataSource {
  IamFlutterMobileLoginResult? nextPasswordResult;
  IamFlutterMobileLoginResult? nextCodeResult;
  IamFlutterMobileLoginResult? nextRegisterResult;
  IamFlutterMobileAuthSession? session;
  final List<Map<String, Object?>> calls = <Map<String, Object?>>[];
  bool signedOut = false;

  @override
  IamFlutterMobileAuthSession? get currentSession => session;

  @override
  Future<IamFlutterMobileLoginResult> signInWithPassword({
    required String password,
    required String username,
    String? accountType,
  }) async {
    calls.add(<String, Object?>{
      'action': 'password',
      'username': username,
      'password': password,
      'accountType': accountType,
    });
    final result = nextPasswordResult;
    if (result != null) {
      if (result is IamFlutterMobileLoginSessionResult) {
        session = result.session;
      }
      return result;
    }
    final created = testIamSession();
    session = created;
    return IamFlutterMobileLoginSessionResult(created);
  }

  @override
  Future<IamFlutterMobileLoginResult> signInWithCode({
    required String account,
    required String code,
    String? accountType,
  }) async {
    calls.add(<String, Object?>{
      'action': 'code',
      'account': account,
      'code': code,
      'accountType': accountType,
    });
    final result = nextCodeResult;
    if (result != null) return result;
    final created = testIamSession();
    session = created;
    return IamFlutterMobileLoginSessionResult(created);
  }

  @override
  Future<IamFlutterMobileLoginResult> register(
      IamFlutterMobileRegisterDraft draft) async {
    calls.add(<String, Object?>{
      'action': 'register',
      'account': draft.account,
      'accountType': draft.accountType,
      'channel': draft.channel,
      'organizationName': draft.organizationName,
      'code': draft.code,
    });
    final result = nextRegisterResult;
    if (result != null) return result;
    final created = testIamSession();
    session = created;
    return IamFlutterMobileLoginSessionResult(created);
  }

  @override
  Future<void> requestVerificationCode({
    required String account,
    required IamFlutterMobileVerificationScene scene,
  }) async {
    calls.add(<String, Object?>{
      'action': 'sendCode',
      'account': account,
      'scene': scene.wireName,
    });
  }

  @override
  Future<IamFlutterMobileAuthSession> selectLoginContext(
      Map<String, String> body) async {
    calls.add(<String, Object?>{'action': 'selectContext', ...body});
    final created = session ?? testIamSession();
    session = created;
    return created;
  }

  @override
  Future<void> requestPasswordResetCode(String account) async {
    calls.add(<String, Object?>{'action': 'resetCode', 'account': account});
  }

  @override
  Future<void> resetPassword(IamFlutterMobileAuthResetDraft draft) async {
    calls.add(<String, Object?>{
      'action': 'resetPassword',
      'account': draft.account,
    });
  }

  @override
  Future<void> signOut() async {
    calls.add(<String, Object?>{'action': 'signOut'});
    session = null;
    signedOut = true;
  }
}
