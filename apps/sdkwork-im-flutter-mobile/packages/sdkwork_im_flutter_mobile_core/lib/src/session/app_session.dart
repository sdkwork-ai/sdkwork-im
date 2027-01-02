class ImAppSession {
  const ImAppSession({
    required this.accessToken,
    required this.authToken,
    required this.tenantId,
    required this.organizationId,
    required this.userId,
    this.refreshToken = '',
    this.sessionId = '',
    this.loginScope = '',
  });

  final String accessToken;
  final String authToken;
  final String tenantId;
  final String organizationId;
  final String userId;
  final String refreshToken;
  final String sessionId;
  final String loginScope;

  bool get isComplete =>
      accessToken.isNotEmpty &&
      authToken.isNotEmpty &&
      tenantId.isNotEmpty &&
      organizationId.isNotEmpty &&
      userId.isNotEmpty;

  Map<String, dynamic> toJson() => {
        'accessToken': accessToken,
        'authToken': authToken,
        'tenantId': tenantId,
        'organizationId': organizationId,
        'userId': userId,
        if (refreshToken.isNotEmpty) 'refreshToken': refreshToken,
        if (sessionId.isNotEmpty) 'sessionId': sessionId,
        if (loginScope.isNotEmpty) 'loginScope': loginScope,
      };

  factory ImAppSession.fromJson(Map<String, dynamic> json) {
    final accessToken = json['accessToken']?.toString().trim() ?? '';
    final authToken = json['authToken']?.toString().trim() ?? '';
    final loginScope = json['loginScope']?.toString().trim() ?? '';
    final rawOrganizationId = json['organizationId']?.toString().trim() ?? '';
    // IAM represents a personal (TENANT) login with organization_id 0 or an
    // absent organization. IM's session shape keeps the platform sentinel '0'
    // so every downstream scope uses one non-empty value.
    final organizationId = rawOrganizationId.isEmpty &&
            (loginScope.isEmpty || loginScope == 'TENANT')
        ? '0'
        : rawOrganizationId;
    return ImAppSession(
      accessToken: accessToken,
      authToken: authToken,
      tenantId: json['tenantId']?.toString().trim() ?? '',
      organizationId: organizationId,
      userId: json['userId']?.toString().trim() ?? '',
      refreshToken: json['refreshToken']?.toString().trim() ?? '',
      sessionId: json['sessionId']?.toString().trim() ?? '',
      loginScope: loginScope,
    );
  }
}

const defaultAppSession = ImAppSession(
  accessToken: '',
  authToken: '',
  tenantId: '',
  organizationId: '0',
  userId: '',
);

const imFlutterMobileSessionStorageKey = 'sdkwork-im-flutter-mobile:session:v1';
