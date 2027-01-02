import '../generated/env_config.dart';

class ImEnvironment {
  final String applicationPublicHttpUrl;
  final String applicationPublicWebSocketUrl;
  final String platformApiGatewayHttpUrl;
  final String iamAppApiBaseUrl;
  final String accessToken;

  const ImEnvironment({
    required this.applicationPublicHttpUrl,
    required this.applicationPublicWebSocketUrl,
    required this.platformApiGatewayHttpUrl,
    required this.iamAppApiBaseUrl,
    required this.accessToken,
  });
}

String _trimTrailingSlash(String value) =>
    value.trim().replaceFirst(RegExp(r'/+$'), '');

/// Resolves the IM HTTP API origin for native clients.
///
/// Cloud profiles serve every SDK surface on the platform API gateway, while
/// the application public URL is the web/application edge. Mirror the PC
/// resolver order (`platformApiGatewayHttpUrl` first, then
/// `applicationPublicHttpUrl`) so the Flutter client reaches the same IM
/// surface as PC/H5 in cloud deployments and stays on the collapsed standalone
/// gateway in local development.
String resolveImHttpApiBaseUrl({
  required String platformApiGatewayHttpUrl,
  required String applicationPublicHttpUrl,
}) {
  final gateway = _trimTrailingSlash(platformApiGatewayHttpUrl);
  if (gateway.isNotEmpty) return gateway;
  return _trimTrailingSlash(applicationPublicHttpUrl);
}

/// Resolves the IM realtime WebSocket origin.
///
/// An explicit WebSocket profile value wins; otherwise derive the scheme from
/// the resolved HTTP API origin so HTTP and WS share one host.
String resolveImWebSocketBaseUrl({
  required String explicitWebSocketUrl,
  required String httpApiBaseUrl,
}) {
  final explicit = _trimTrailingSlash(explicitWebSocketUrl);
  if (explicit.isNotEmpty) return explicit;
  final httpBase = _trimTrailingSlash(httpApiBaseUrl);
  if (httpBase.startsWith('https://')) {
    return 'wss://${httpBase.substring('https://'.length)}';
  }
  if (httpBase.startsWith('http://')) {
    return 'ws://${httpBase.substring('http://'.length)}';
  }
  return httpBase;
}

/// Resolves the SDKWork IAM app-api origin.
///
/// Prefer the explicit IAM base URL, then the platform API gateway, then the
/// application public origin.
String resolveIamAppApiBaseUrl({
  required String iamAppApiBaseUrl,
  required String platformApiGatewayHttpUrl,
  required String applicationPublicHttpUrl,
}) {
  final iam = _trimTrailingSlash(iamAppApiBaseUrl);
  if (iam.isNotEmpty) return iam;
  final gateway = _trimTrailingSlash(platformApiGatewayHttpUrl);
  if (gateway.isNotEmpty) return gateway;
  return _trimTrailingSlash(applicationPublicHttpUrl);
}

ImEnvironment resolveEnvironment({String? httpApiBaseUrlOverride}) {
  final platformGateway = AppEnvConfig.platformApiGatewayHttpUrl;
  final applicationPublic = AppEnvConfig.applicationPublicHttpUrl;
  final resolvedHttpApiBaseUrl = httpApiBaseUrlOverride?.trim().isNotEmpty == true
      ? _trimTrailingSlash(httpApiBaseUrlOverride!)
      : resolveImHttpApiBaseUrl(
          platformApiGatewayHttpUrl: platformGateway,
          applicationPublicHttpUrl: applicationPublic,
        );
  return ImEnvironment(
    applicationPublicHttpUrl: resolvedHttpApiBaseUrl,
    applicationPublicWebSocketUrl: resolveImWebSocketBaseUrl(
      explicitWebSocketUrl: AppEnvConfig.applicationPublicWebSocketUrl,
      httpApiBaseUrl: resolvedHttpApiBaseUrl,
    ),
    platformApiGatewayHttpUrl: platformGateway,
    iamAppApiBaseUrl: resolveIamAppApiBaseUrl(
      iamAppApiBaseUrl: AppEnvConfig.iamAppApiBaseUrl,
      platformApiGatewayHttpUrl: platformGateway,
      applicationPublicHttpUrl: applicationPublic,
    ),
    accessToken: AppEnvConfig.accessToken,
  );
}
