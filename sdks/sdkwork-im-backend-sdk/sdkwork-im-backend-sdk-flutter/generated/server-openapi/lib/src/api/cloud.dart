import 'dart:convert';
import '../http/client.dart';
import '../models.dart';

import 'paths.dart';
import 'response_helpers.dart';


class CloudApi {
  final HttpClient _client;

  CloudApi(this._client);

  /// List tenant applications
  Future<CloudBackendApplicationsListResponse?> backendApplicationsList([int? pageSize, String? cursor]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.backendPath('/admin/cloud/applications'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendApplicationsListResponse.fromJson(map);
    })();
  }

  /// Create an IM application
  Future<CloudBackendApplicationsCreateResponse201?> backendApplicationsCreate(CloudCreateApplicationRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.backendPath('/admin/cloud/applications'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendApplicationsCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve an IM application
  Future<CloudBackendApplicationsRetrieveResponse?> backendApplicationsRetrieve(String applicationId) async {
    final response = await _client.get(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendApplicationsRetrieveResponse.fromJson(map);
    })();
  }

  /// Update an IM application
  Future<CloudBackendApplicationsUpdateResponse?> backendApplicationsUpdate(String applicationId, CloudUpdateApplicationRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendApplicationsUpdateResponse.fromJson(map);
    })();
  }

  /// List application environments
  Future<CloudBackendEnvironmentsListResponse?> backendEnvironmentsList(String applicationId) async {
    final response = await _client.get(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendEnvironmentsListResponse.fromJson(map);
    })();
  }

  /// List environment credentials (masked)
  Future<CloudBackendCredentialsListResponse?> backendCredentialsList(String applicationId, String environment) async {
    final response = await _client.get(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/credentials'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendCredentialsListResponse.fromJson(map);
    })();
  }

  /// Create a client credential or server key
  Future<CloudBackendCredentialsCreateResponse201?> backendCredentialsCreate(String applicationId, String environment, CloudCreateCredentialRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/credentials'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendCredentialsCreateResponse201.fromJson(map);
    })();
  }

  /// Revoke an environment credential
  Future<CloudBackendCredentialsRevokeResponse?> backendCredentialsRevoke(String applicationId, String environment, String credentialId) async {
    final response = await _client.post(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/credentials/${serializePathParameter(credentialId, const PathParameterSpec('credentialId', 'simple', false))}/revoke'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendCredentialsRevokeResponse.fromJson(map);
    })();
  }

  /// Rotate an environment credential
  Future<CloudBackendCredentialsRotateResponse?> backendCredentialsRotate(String applicationId, String environment, String credentialId) async {
    final response = await _client.post(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/credentials/${serializePathParameter(credentialId, const PathParameterSpec('credentialId', 'simple', false))}/rotate'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendCredentialsRotateResponse.fromJson(map);
    })();
  }

  /// List environment application users
  Future<CloudBackendUsersListResponse?> backendUsersList(String applicationId, String environment, [int? pageSize, String? cursor, String? status]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('status', status, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/users'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendUsersListResponse.fromJson(map);
    })();
  }

  /// Create an environment application user
  Future<CloudBackendUsersCreateResponse201?> backendUsersCreate(String applicationId, String environment, CloudCreateUserRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/users'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendUsersCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve an environment application user
  Future<CloudBackendUsersRetrieveResponse?> backendUsersRetrieve(String applicationId, String environment, String userId) async {
    final response = await _client.get(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/users/${serializePathParameter(userId, const PathParameterSpec('userId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendUsersRetrieveResponse.fromJson(map);
    })();
  }

  /// Update an environment application user
  Future<CloudBackendUsersUpdateResponse?> backendUsersUpdate(String applicationId, String environment, String userId, CloudUpdateUserRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/users/${serializePathParameter(userId, const PathParameterSpec('userId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendUsersUpdateResponse.fromJson(map);
    })();
  }

  /// Retrieve environment usage for a calendar month
  Future<CloudBackendUsageRetrieveResponse?> backendUsageRetrieve(String applicationId, String environment, [String? period]) async {
    final query = buildQueryString([
      QueryParameterSpec('period', period, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.backendPath('/admin/cloud/applications/${serializePathParameter(applicationId, const PathParameterSpec('applicationId', 'simple', false))}/environments/${serializePathParameter(environment, const PathParameterSpec('environment', 'simple', false))}/usage'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudBackendUsageRetrieveResponse.fromJson(map);
    })();
  }
}

class PathParameterSpec {
  final String name;
  final String style;
  final bool explode;

  const PathParameterSpec(this.name, this.style, this.explode);
}

String serializePathParameter(dynamic value, PathParameterSpec spec) {
  if (value == null) return '';
  final style = spec.style.trim().isEmpty ? 'simple' : spec.style;
  if (value is Iterable) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (value is Map) {
    return serializePathObject(spec.name, value, style, spec.explode);
  }
  return pathPrimitivePrefix(spec.name, style) + Uri.encodeComponent(value.toString());
}

String serializePathArray(String name, Iterable values, String style, bool explode) {
  final serialized = values.where((item) => item != null).map((item) => Uri.encodeComponent(item.toString())).toList();
  if (serialized.isEmpty) return pathPrefix(name, style);
  if (style == 'matrix') {
    if (explode) {
      return serialized.map((item) => ';$name=$item').join();
    }
    return ';$name=${serialized.join(',')}';
  }
  final separator = explode ? '.' : ',';
  return pathPrefix(name, style) + serialized.join(separator);
}

String serializePathObject(String name, Map values, String style, bool explode) {
  final entries = <String>[];
  final exploded = <String>[];
  values.forEach((key, value) {
    if (value == null) return;
    final escapedKey = Uri.encodeComponent(key.toString());
    final escapedValue = Uri.encodeComponent(value.toString());
    if (explode) {
      if (style == 'matrix') {
        exploded.add(';$escapedKey=$escapedValue');
      } else {
        exploded.add('$escapedKey=$escapedValue');
      }
    } else {
      entries.add(escapedKey);
      entries.add(escapedValue);
    }
  });
  if (style == 'matrix') {
    if (explode) return exploded.join();
    return ';$name=${entries.join(',')}';
  }
  if (explode) {
    final separator = style == 'label' ? '.' : ',';
    return pathPrefix(name, style) + exploded.join(separator);
  }
  return pathPrefix(name, style) + entries.join(',');
}

String pathPrefix(String name, String style) {
  if (style == 'label') return '.';
  if (style == 'matrix') return ';$name';
  return '';
}

String pathPrimitivePrefix(String name, String style) {
  return style == 'matrix' ? ';$name=' : pathPrefix(name, style);
}
class QueryParameterSpec {
  final String name;
  final dynamic value;
  final String style;
  final bool explode;
  final bool allowReserved;
  final String? contentType;

  const QueryParameterSpec(
    this.name,
    this.value,
    this.style,
    this.explode,
    this.allowReserved,
    this.contentType,
  );
}

String buildQueryString(List<QueryParameterSpec> parameters) {
  final pairs = <String>[];
  for (final parameter in parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

void appendSerializedParameter(List<String> pairs, QueryParameterSpec parameter) {
  final value = parameter.value;
  if (value == null) return;

  final contentType = parameter.contentType;
  if (contentType != null && contentType.trim().isNotEmpty) {
    pairs.add('${urlEncode(parameter.name)}=${encodeQueryValue(jsonEncode(value), parameter.allowReserved)}');
    return;
  }

  final style = parameter.style.trim().isEmpty ? 'form' : parameter.style;
  if (style == 'deepObject' && value is Map) {
    appendDeepObjectParameter(pairs, parameter.name, value, parameter.allowReserved);
    return;
  }
  if (value is Iterable) {
    appendArrayParameter(pairs, parameter.name, value, style, parameter.explode, parameter.allowReserved);
    return;
  }
  if (value is Map) {
    appendObjectParameter(pairs, parameter.name, value, style, parameter.explode, parameter.allowReserved);
    return;
  }
  pairs.add('${urlEncode(parameter.name)}=${encodeQueryValue(value.toString(), parameter.allowReserved)}');
}

void appendArrayParameter(
  List<String> pairs,
  String name,
  Iterable values,
  String style,
  bool explode,
  bool allowReserved,
) {
  final serialized = values.where((item) => item != null).map((item) => item.toString()).toList();
  if (serialized.isEmpty) return;
  if (style == 'form' && explode) {
    for (final item in serialized) {
      pairs.add('${urlEncode(name)}=${encodeQueryValue(item, allowReserved)}');
    }
    return;
  }
  pairs.add('${urlEncode(name)}=${encodeQueryValue(serialized.join(','), allowReserved)}');
}

void appendObjectParameter(
  List<String> pairs,
  String name,
  Map values,
  String style,
  bool explode,
  bool allowReserved,
) {
  final serialized = <String>[];
  values.forEach((key, value) {
    if (value == null) return;
    if (style == 'form' && explode) {
      pairs.add('${urlEncode(key.toString())}=${encodeQueryValue(value.toString(), allowReserved)}');
      return;
    }
    serialized.add(key.toString());
    serialized.add(value.toString());
  });
  if (serialized.isNotEmpty) {
    pairs.add('${urlEncode(name)}=${encodeQueryValue(serialized.join(','), allowReserved)}');
  }
}

void appendDeepObjectParameter(List<String> pairs, String name, Map values, bool allowReserved) {
  values.forEach((key, value) {
    if (value != null) {
      pairs.add('${urlEncode('$name[$key]')}=${encodeQueryValue(value.toString(), allowReserved)}');
    }
  });
}

String encodeQueryValue(String value, bool allowReserved) {
  var encoded = urlEncode(value);
  if (!allowReserved) return encoded;
  const replacements = <String, String>{
    '%3A': ':',
    '%2F': '/',
    '%3F': '?',
    '%23': '#',
    '%5B': '[',
    '%5D': ']',
    '%40': '@',
    '%21': '!',
    '%24': r'$',
    '%26': '&',
    '%27': "'",
    '%28': '(',
    '%29': ')',
    '%2A': '*',
    '%2B': '+',
    '%2C': ',',
    '%3B': ';',
    '%3D': '=',
  };
  replacements.forEach((escaped, reserved) {
    encoded = encoded.replaceAll(escaped, reserved);
  });
  return encoded;
}

String urlEncode(String value) => Uri.encodeQueryComponent(value);
