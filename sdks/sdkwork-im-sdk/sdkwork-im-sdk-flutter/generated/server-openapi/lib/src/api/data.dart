import 'dart:convert';
import '../http/client.dart';
import '../models.dart';

import 'paths.dart';
import 'response_helpers.dart';


class DataApi {
  final HttpClient _client;

  DataApi(this._client);

  /// List data channels visible to the caller with cursor pagination
  Future<DataChannelsListResponse?> channelsList([int? pageSize, String? cursor]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/data/channels'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsListResponse.fromJson(map);
    })();
  }

  /// Create a direct, group, or broadcast data channel
  Future<DataChannelsCreateResponse201?> channelsCreate(CreateDataChannelRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/data/channels'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve one data channel visible to the caller
  Future<DataChannelsRetrieveResponse?> channelsRetrieve(String channelId) async {
    final response = await _client.get(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsRetrieveResponse.fromJson(map);
    })();
  }

  /// Update data channel policy for the channel owner
  Future<DataChannelsUpdateResponse?> channelsUpdate(String channelId, UpdateDataChannelRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsUpdateResponse.fromJson(map);
    })();
  }

  /// Delete a data channel owned by the caller
  Future<void> channelsDelete(String channelId) async {
    await _client.delete(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}'));
  }

  /// List members of a data channel
  Future<DataChannelsMembersListResponse?> channelsMembersList(String channelId, [int? pageSize, String? cursor]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}/members'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsMembersListResponse.fromJson(map);
    })();
  }

  /// Add or join a data channel member
  Future<DataChannelsMembersCreateResponse201?> channelsMembersCreate(String channelId, AddDataMemberRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}/members'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsMembersCreateResponse201.fromJson(map);
    })();
  }

  /// Remove a member from a data channel or leave it
  Future<void> channelsMembersDelete(String channelId, String principalId) async {
    await _client.delete(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}/members/${serializePathParameter(principalId, const PathParameterSpec('principalId', 'simple', false))}'));
  }

  /// Pull retained data channel messages after a cursor
  Future<DataChannelsMessagesListResponse?> channelsMessagesList(String channelId, [int? pageSize, String? cursor]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}/messages'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsMessagesListResponse.fromJson(map);
    })();
  }

  /// Publish a data message to a channel
  Future<DataChannelsMessagesCreateResponse201?> channelsMessagesCreate(String channelId, PublishDataMessageRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}/messages'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsMessagesCreateResponse201.fromJson(map);
    })();
  }

  /// Acknowledge delivered data channel messages through a sequence
  Future<DataChannelsAckResponse?> channelsAck(String channelId, AckDataMessagesRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/data/channels/${serializePathParameter(channelId, const PathParameterSpec('channelId', 'simple', false))}/ack'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataChannelsAckResponse.fromJson(map);
    })();
  }

  /// Retrieve data transfer runtime statistics
  Future<DataStatsRetrieveResponse?> statsRetrieve() async {
    final response = await _client.get(ApiPaths.imPath('/data/stats'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : DataStatsRetrieveResponse.fromJson(map);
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
