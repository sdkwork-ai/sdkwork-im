import 'package:sdkwork_common_flutter/sdkwork_common_flutter.dart';
import 'src/http/client.dart';
import 'src/api/presence.dart';
import 'src/api/realtime.dart';
import 'src/api/calls.dart';
import 'src/api/social.dart';
import 'src/api/chat.dart';
import 'src/api/spaces.dart';
import 'src/api/cloud.dart';
import 'src/api/data.dart';

class SdkworkImClient {
  final HttpClient _httpClient;

  late final PresenceApi presence;
  late final RealtimeApi realtime;
  late final CallsApi calls;
  late final SocialApi social;
  late final ChatApi chat;
  late final SpacesApi spaces;
  late final CloudApi cloud;
  late final DataApi data;

  SdkworkImClient({
    required SdkConfig config,
  }) : _httpClient = HttpClient(config: config) {
    presence = PresenceApi(_httpClient);
    realtime = RealtimeApi(_httpClient);
    calls = CallsApi(_httpClient);
    social = SocialApi(_httpClient);
    chat = ChatApi(_httpClient);
    spaces = SpacesApi(_httpClient);
    cloud = CloudApi(_httpClient);
    data = DataApi(_httpClient);
  }

  factory SdkworkImClient.withBaseUrl({
    required String baseUrl,
    String? apiKey,
    String? authToken,
    String? accessToken,
    String apiKeyHeader = 'X-API-Key',
    bool apiKeyAsBearer = false,
    Map<String, String>? headers,
    int timeout = 30000,
  }) {
    return SdkworkImClient(
      config: SdkConfig(
        baseUrl: baseUrl,
        timeout: timeout,
        headers: headers ?? const {},
        apiKey: apiKey,
        apiKeyHeader: apiKeyHeader,
        apiKeyAsBearer: apiKeyAsBearer,
        authToken: authToken,
        accessToken: accessToken,
      ),
    );
  }

  void setApiKey(String apiKey) {
    _httpClient.setApiKey(apiKey);
  }

  void setAuthToken(String token) {
    _httpClient.setAuthToken(token);
  }

  void setAccessToken(String token) {
    _httpClient.setAccessToken(token);
  }

  void setHeader(String key, String value) {
    _httpClient.setHeader(key, value);
  }
}
