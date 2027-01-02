import 'dart:convert';
import '../http/client.dart';
import '../models.dart';

import 'paths.dart';
import 'response_helpers.dart';


class CloudApi {
  final HttpClient _client;

  CloudApi(this._client);

  /// List application users
  Future<CloudUsersListResponse?> usersList([int? pageSize, String? cursor, String? status]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('status', status, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/users'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudUsersListResponse.fromJson(map);
    })();
  }

  /// Create an application user
  Future<CloudUsersCreateResponse201?> usersCreate(CloudCreateUserRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/users'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudUsersCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve an application user
  Future<CloudUsersRetrieveResponse?> usersRetrieve(String userId) async {
    final response = await _client.get(ApiPaths.imPath('/cloud/users/${serializePathParameter(userId, const PathParameterSpec('userId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudUsersRetrieveResponse.fromJson(map);
    })();
  }

  /// Update an application user
  Future<CloudUsersUpdateResponse?> usersUpdate(String userId, CloudUpdateUserRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.imPath('/cloud/users/${serializePathParameter(userId, const PathParameterSpec('userId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudUsersUpdateResponse.fromJson(map);
    })();
  }

  /// Issue an application user login token
  Future<CloudUsersTokensCreateResponse201?> usersTokensCreate(String userId, CloudIssueTokenRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/users/${serializePathParameter(userId, const PathParameterSpec('userId', 'simple', false))}/tokens'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudUsersTokensCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve an application conversation
  Future<CloudConversationsRetrieveResponse?> conversationsRetrieve(String conversationId) async {
    final response = await _client.get(ApiPaths.imPath('/cloud/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudConversationsRetrieveResponse.fromJson(map);
    })();
  }

  /// List application conversation messages
  Future<CloudMessagesListResponse?> messagesList(String conversationId, [int? pageSize, String? beforeSeq, String? afterSeq]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('before_seq', beforeSeq, 'form', true, false, null),
      QueryParameterSpec('after_seq', afterSeq, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/messages'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudMessagesListResponse.fromJson(map);
    })();
  }

  /// Send a message as the application or an application user
  Future<CloudMessagesCreateResponse201?> messagesCreate(String conversationId, CloudSendMessageRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/messages'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudMessagesCreateResponse201.fromJson(map);
    })();
  }

  /// Create an application group conversation
  Future<CloudGroupsCreateResponse201?> groupsCreate(CloudCreateGroupConversationRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/conversations/groups'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudGroupsCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve application usage for a calendar month
  Future<CloudUsageRetrieveResponse?> usageRetrieve([String? period]) async {
    final query = buildQueryString([
      QueryParameterSpec('period', period, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/usage'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudUsageRetrieveResponse.fromJson(map);
    })();
  }

  /// Retrieve the current application user
  Future<CloudClientMeRetrieveResponse?> clientMeRetrieve() async {
    final response = await _client.get(ApiPaths.imPath('/cloud/client/me'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMeRetrieveResponse.fromJson(map);
    })();
  }

  /// Create or reuse a direct conversation
  Future<CloudClientDirectConversationsCreateResponse201?> clientDirectConversationsCreate(CloudCreateDirectConversationRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/direct'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientDirectConversationsCreateResponse201.fromJson(map);
    })();
  }

  /// Create a group conversation
  Future<CloudClientGroupConversationsCreateResponse201?> clientGroupConversationsCreate(CloudCreateGroupConversationRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/groups'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientGroupConversationsCreateResponse201.fromJson(map);
    })();
  }

  /// List the current user inbox
  Future<CloudClientConversationsListResponse?> clientConversationsList([int? pageSize, String? cursor]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/client/conversations'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsListResponse.fromJson(map);
    })();
  }

  /// Retrieve a conversation
  Future<CloudClientConversationsRetrieveResponse?> clientConversationsRetrieve(String conversationId) async {
    final response = await _client.get(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsRetrieveResponse.fromJson(map);
    })();
  }

  /// Update group conversation metadata
  Future<CloudClientConversationsUpdateResponse?> clientConversationsUpdate(String conversationId, CloudUpdateConversationRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsUpdateResponse.fromJson(map);
    })();
  }

  /// List conversation history
  Future<CloudClientMessagesListResponse?> clientMessagesList(String conversationId, [int? pageSize, String? beforeSeq, String? afterSeq]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('before_seq', beforeSeq, 'form', true, false, null),
      QueryParameterSpec('after_seq', afterSeq, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/messages'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMessagesListResponse.fromJson(map);
    })();
  }

  /// Send a message as the current user
  Future<CloudClientMessagesCreateResponse201?> clientMessagesCreate(String conversationId, CloudSendMessageRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/messages'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMessagesCreateResponse201.fromJson(map);
    })();
  }

  /// Edit a message sent by the current user
  Future<CloudClientMessagesUpdateResponse?> clientMessagesUpdate(String conversationId, String messageId, CloudEditMessageRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/messages/${serializePathParameter(messageId, const PathParameterSpec('messageId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMessagesUpdateResponse.fromJson(map);
    })();
  }

  /// Recall a message
  Future<CloudClientMessagesRecallResponse?> clientMessagesRecall(String conversationId, String messageId) async {
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/messages/${serializePathParameter(messageId, const PathParameterSpec('messageId', 'simple', false))}/recall'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMessagesRecallResponse.fromJson(map);
    })();
  }

  /// Mark a conversation read through a sequence
  Future<CloudClientConversationsReadResponse?> clientConversationsRead(String conversationId, CloudMarkReadRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/read'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsReadResponse.fromJson(map);
    })();
  }

  /// List conversation members
  Future<CloudClientMembersListResponse?> clientMembersList(String conversationId, [int? pageSize, String? cursor]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/members'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMembersListResponse.fromJson(map);
    })();
  }

  /// Add group conversation members
  Future<CloudClientMembersCreateResponse201?> clientMembersCreate(String conversationId, CloudAddMembersRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/members'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMembersCreateResponse201.fromJson(map);
    })();
  }

  /// Remove a group conversation member
  Future<void> clientMembersDelete(String conversationId, String userId) async {
    await _client.delete(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/members/${serializePathParameter(userId, const PathParameterSpec('userId', 'simple', false))}'));
  }

  /// Update a conversation member
  Future<CloudClientMembersUpdateResponse?> clientMembersUpdate(String conversationId, String userId, CloudUpdateMemberRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/members/${serializePathParameter(userId, const PathParameterSpec('userId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMembersUpdateResponse.fromJson(map);
    })();
  }

  /// Leave a conversation
  Future<CloudClientConversationsLeaveResponse?> clientConversationsLeave(String conversationId) async {
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/leave'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsLeaveResponse.fromJson(map);
    })();
  }

  /// Dissolve a group conversation
  Future<CloudClientConversationsDissolveResponse?> clientConversationsDissolve(String conversationId) async {
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/dissolve'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsDissolveResponse.fromJson(map);
    })();
  }

  /// Transfer group ownership
  Future<CloudClientConversationsTransferResponse?> clientConversationsTransfer(String conversationId, CloudTransferOwnerRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/transfer'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsTransferResponse.fromJson(map);
    })();
  }

  /// Update per-user conversation preferences
  Future<CloudClientConversationsPreferencesUpdateResponse?> clientConversationsPreferencesUpdate(String conversationId, CloudConversationPreferencesRequest body) async {
    final payload = body.toJson();
    final response = await _client.put(ApiPaths.imPath('/cloud/client/conversations/${serializePathParameter(conversationId, const PathParameterSpec('conversationId', 'simple', false))}/preferences'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientConversationsPreferencesUpdateResponse.fromJson(map);
    })();
  }

  /// List per-user sync events after a sequence
  Future<CloudClientSyncListResponse?> clientSyncList([String? since, int? pageSize]) async {
    final query = buildQueryString([
      QueryParameterSpec('since', since, 'form', true, false, null),
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/client/sync'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientSyncListResponse.fromJson(map);
    })();
  }

  /// List the current user devices
  Future<CloudClientMeDevicesListResponse?> clientMeDevicesList() async {
    final response = await _client.get(ApiPaths.imPath('/cloud/client/me/devices'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientMeDevicesListResponse.fromJson(map);
    })();
  }

  /// Revoke a user device and its sessions
  Future<void> clientMeDevicesDelete(String deviceId) async {
    await _client.delete(ApiPaths.imPath('/cloud/client/me/devices/${serializePathParameter(deviceId, const PathParameterSpec('deviceId', 'simple', false))}'));
  }

  /// Revoke a user session
  Future<CloudClientSessionsRevokeResponse?> clientSessionsRevoke(String sessionId) async {
    final response = await _client.post(ApiPaths.imPath('/cloud/client/sessions/${serializePathParameter(sessionId, const PathParameterSpec('sessionId', 'simple', false))}/revoke'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientSessionsRevokeResponse.fromJson(map);
    })();
  }

  /// Revoke the current user session
  Future<CloudClientLogoutResponse?> clientLogout() async {
    final response = await _client.post(ApiPaths.imPath('/cloud/client/logout'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientLogoutResponse.fromJson(map);
    })();
  }

  /// List application game rooms
  Future<CloudGameRoomsListResponse?> gameRoomsList([int? pageSize, String? cursor, String? status]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null),
      QueryParameterSpec('status', status, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/game_rooms'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudGameRoomsListResponse.fromJson(map);
    })();
  }

  /// Create an application game room
  Future<CloudGameRoomsCreateResponse201?> gameRoomsCreate(CloudCreateGameRoomRequest body) async {
    final payload = body.toJson();
    final response = await _client.post(ApiPaths.imPath('/cloud/game_rooms'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudGameRoomsCreateResponse201.fromJson(map);
    })();
  }

  /// Retrieve an application game room
  Future<CloudGameRoomsRetrieveResponse?> gameRoomsRetrieve(String roomId) async {
    final response = await _client.get(ApiPaths.imPath('/cloud/game_rooms/${serializePathParameter(roomId, const PathParameterSpec('roomId', 'simple', false))}'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudGameRoomsRetrieveResponse.fromJson(map);
    })();
  }

  /// Update an application game room
  Future<CloudGameRoomsUpdateResponse?> gameRoomsUpdate(String roomId, CloudUpdateGameRoomRequest body) async {
    final payload = body.toJson();
    final response = await _client.patch(ApiPaths.imPath('/cloud/game_rooms/${serializePathParameter(roomId, const PathParameterSpec('roomId', 'simple', false))}'), body: payload, contentType: 'application/json');
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudGameRoomsUpdateResponse.fromJson(map);
    })();
  }

  /// Dissolve an application game room
  Future<void> gameRoomsDelete(String roomId) async {
    await _client.delete(ApiPaths.imPath('/cloud/game_rooms/${serializePathParameter(roomId, const PathParameterSpec('roomId', 'simple', false))}'));
  }

  /// List active application game rooms
  Future<CloudClientGameRoomsListResponse?> clientGameRoomsList([int? pageSize, String? cursor]) async {
    final query = buildQueryString([
      QueryParameterSpec('page_size', pageSize, 'form', true, false, null),
      QueryParameterSpec('cursor', cursor, 'form', true, false, null)
    ]);
    final response = await _client.get(ApiPaths.appendQueryString(ApiPaths.imPath('/cloud/client/game_rooms'), query));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientGameRoomsListResponse.fromJson(map);
    })();
  }

  /// Join a game room
  Future<CloudClientGameRoomsJoinResponse?> clientGameRoomsJoin(String roomId) async {
    final response = await _client.post(ApiPaths.imPath('/cloud/client/game_rooms/${serializePathParameter(roomId, const PathParameterSpec('roomId', 'simple', false))}/join'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientGameRoomsJoinResponse.fromJson(map);
    })();
  }

  /// Leave a game room
  Future<CloudClientGameRoomsLeaveResponse?> clientGameRoomsLeave(String roomId) async {
    final response = await _client.post(ApiPaths.imPath('/cloud/client/game_rooms/${serializePathParameter(roomId, const PathParameterSpec('roomId', 'simple', false))}/leave'));
    return (() {
      final map = sdkworkResponseAsMap(response);
      return map == null ? null : CloudClientGameRoomsLeaveResponse.fromJson(map);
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
