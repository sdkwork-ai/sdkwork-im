import Foundation

public class CloudApi {
    private let client: HttpClient
    
    public init(client: HttpClient) {
        self.client = client
    }

    /// List application users
    public func usersList(pageSize: Int? = nil, cursor: String? = nil, status: String? = nil) async throws -> CloudUsersListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "cursor", value: cursor, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "status", value: status, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/users"), query), responseType: CloudUsersListResponse.self)
    }

    /// Create an application user
    public func usersCreate(body: CloudCreateUserRequest) async throws -> CloudUsersCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/users"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudUsersCreateResponse201.self)
    }

    /// Retrieve an application user
    public func usersRetrieve(userId: String) async throws -> CloudUsersRetrieveResponse? {
        return try await client.get(ApiPaths.imPath("/cloud/users/\(serializePathParameter(userId, PathParameterSpec(name: "userId", style: "simple", explode: false)))"), responseType: CloudUsersRetrieveResponse.self)
    }

    /// Update an application user
    public func usersUpdate(userId: String, body: CloudUpdateUserRequest) async throws -> CloudUsersUpdateResponse? {
        return try await client.patch(ApiPaths.imPath("/cloud/users/\(serializePathParameter(userId, PathParameterSpec(name: "userId", style: "simple", explode: false)))"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudUsersUpdateResponse.self)
    }

    /// Issue an application user login token
    public func usersTokensCreate(userId: String, body: CloudIssueTokenRequest) async throws -> CloudUsersTokensCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/users/\(serializePathParameter(userId, PathParameterSpec(name: "userId", style: "simple", explode: false)))/tokens"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudUsersTokensCreateResponse201.self)
    }

    /// Retrieve an application conversation
    public func conversationsRetrieve(conversationId: String) async throws -> CloudConversationsRetrieveResponse? {
        return try await client.get(ApiPaths.imPath("/cloud/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))"), responseType: CloudConversationsRetrieveResponse.self)
    }

    /// List application conversation messages
    public func messagesList(conversationId: String, pageSize: Int? = nil, beforeSeq: String? = nil, afterSeq: String? = nil) async throws -> CloudMessagesListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "before_seq", value: beforeSeq, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "after_seq", value: afterSeq, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/messages"), query), responseType: CloudMessagesListResponse.self)
    }

    /// Send a message as the application or an application user
    public func messagesCreate(conversationId: String, body: CloudSendMessageRequest) async throws -> CloudMessagesCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/messages"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudMessagesCreateResponse201.self)
    }

    /// Create an application group conversation
    public func groupsCreate(body: CloudCreateGroupConversationRequest) async throws -> CloudGroupsCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/conversations/groups"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudGroupsCreateResponse201.self)
    }

    /// Retrieve application usage for a calendar month
    public func usageRetrieve(period: String? = nil) async throws -> CloudUsageRetrieveResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "period", value: period, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/usage"), query), responseType: CloudUsageRetrieveResponse.self)
    }

    /// Retrieve the current application user
    public func clientMeRetrieve() async throws -> CloudClientMeRetrieveResponse? {
        return try await client.get(ApiPaths.imPath("/cloud/client/me"), responseType: CloudClientMeRetrieveResponse.self)
    }

    /// Create or reuse a direct conversation
    public func clientDirectConversationsCreate(body: CloudCreateDirectConversationRequest) async throws -> CloudClientDirectConversationsCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/direct"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientDirectConversationsCreateResponse201.self)
    }

    /// Create a group conversation
    public func clientGroupConversationsCreate(body: CloudCreateGroupConversationRequest) async throws -> CloudClientGroupConversationsCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/groups"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientGroupConversationsCreateResponse201.self)
    }

    /// List the current user inbox
    public func clientConversationsList(pageSize: Int? = nil, cursor: String? = nil) async throws -> CloudClientConversationsListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "cursor", value: cursor, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations"), query), responseType: CloudClientConversationsListResponse.self)
    }

    /// Retrieve a conversation
    public func clientConversationsRetrieve(conversationId: String) async throws -> CloudClientConversationsRetrieveResponse? {
        return try await client.get(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))"), responseType: CloudClientConversationsRetrieveResponse.self)
    }

    /// Update group conversation metadata
    public func clientConversationsUpdate(conversationId: String, body: CloudUpdateConversationRequest) async throws -> CloudClientConversationsUpdateResponse? {
        return try await client.patch(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientConversationsUpdateResponse.self)
    }

    /// List conversation history
    public func clientMessagesList(conversationId: String, pageSize: Int? = nil, beforeSeq: String? = nil, afterSeq: String? = nil) async throws -> CloudClientMessagesListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "before_seq", value: beforeSeq, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "after_seq", value: afterSeq, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/messages"), query), responseType: CloudClientMessagesListResponse.self)
    }

    /// Send a message as the current user
    public func clientMessagesCreate(conversationId: String, body: CloudSendMessageRequest) async throws -> CloudClientMessagesCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/messages"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientMessagesCreateResponse201.self)
    }

    /// Edit a message sent by the current user
    public func clientMessagesUpdate(conversationId: String, messageId: String, body: CloudEditMessageRequest) async throws -> CloudClientMessagesUpdateResponse? {
        return try await client.patch(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/messages/\(serializePathParameter(messageId, PathParameterSpec(name: "messageId", style: "simple", explode: false)))"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientMessagesUpdateResponse.self)
    }

    /// Recall a message
    public func clientMessagesRecall(conversationId: String, messageId: String) async throws -> CloudClientMessagesRecallResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/messages/\(serializePathParameter(messageId, PathParameterSpec(name: "messageId", style: "simple", explode: false)))/recall"), body: nil, responseType: CloudClientMessagesRecallResponse.self)
    }

    /// Mark a conversation read through a sequence
    public func clientConversationsRead(conversationId: String, body: CloudMarkReadRequest) async throws -> CloudClientConversationsReadResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/read"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientConversationsReadResponse.self)
    }

    /// List conversation members
    public func clientMembersList(conversationId: String, pageSize: Int? = nil, cursor: String? = nil) async throws -> CloudClientMembersListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "cursor", value: cursor, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/members"), query), responseType: CloudClientMembersListResponse.self)
    }

    /// Add group conversation members
    public func clientMembersCreate(conversationId: String, body: CloudAddMembersRequest) async throws -> CloudClientMembersCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/members"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientMembersCreateResponse201.self)
    }

    /// Remove a group conversation member
    public func clientMembersDelete(conversationId: String, userId: String) async throws -> Void {
        _ = try await client.delete(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/members/\(serializePathParameter(userId, PathParameterSpec(name: "userId", style: "simple", explode: false)))"))
    }

    /// Update a conversation member
    public func clientMembersUpdate(conversationId: String, userId: String, body: CloudUpdateMemberRequest) async throws -> CloudClientMembersUpdateResponse? {
        return try await client.patch(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/members/\(serializePathParameter(userId, PathParameterSpec(name: "userId", style: "simple", explode: false)))"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientMembersUpdateResponse.self)
    }

    /// Leave a conversation
    public func clientConversationsLeave(conversationId: String) async throws -> CloudClientConversationsLeaveResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/leave"), body: nil, responseType: CloudClientConversationsLeaveResponse.self)
    }

    /// Dissolve a group conversation
    public func clientConversationsDissolve(conversationId: String) async throws -> CloudClientConversationsDissolveResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/dissolve"), body: nil, responseType: CloudClientConversationsDissolveResponse.self)
    }

    /// Transfer group ownership
    public func clientConversationsTransfer(conversationId: String, body: CloudTransferOwnerRequest) async throws -> CloudClientConversationsTransferResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/transfer"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientConversationsTransferResponse.self)
    }

    /// Update per-user conversation preferences
    public func clientConversationsPreferencesUpdate(conversationId: String, body: CloudConversationPreferencesRequest) async throws -> CloudClientConversationsPreferencesUpdateResponse? {
        return try await client.put(ApiPaths.imPath("/cloud/client/conversations/\(serializePathParameter(conversationId, PathParameterSpec(name: "conversationId", style: "simple", explode: false)))/preferences"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudClientConversationsPreferencesUpdateResponse.self)
    }

    /// List per-user sync events after a sequence
    public func clientSyncList(since: String? = nil, pageSize: Int? = nil) async throws -> CloudClientSyncListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "since", value: since, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/sync"), query), responseType: CloudClientSyncListResponse.self)
    }

    /// List the current user devices
    public func clientMeDevicesList() async throws -> CloudClientMeDevicesListResponse? {
        return try await client.get(ApiPaths.imPath("/cloud/client/me/devices"), responseType: CloudClientMeDevicesListResponse.self)
    }

    /// Revoke a user device and its sessions
    public func clientMeDevicesDelete(deviceId: String) async throws -> Void {
        _ = try await client.delete(ApiPaths.imPath("/cloud/client/me/devices/\(serializePathParameter(deviceId, PathParameterSpec(name: "deviceId", style: "simple", explode: false)))"))
    }

    /// Revoke a user session
    public func clientSessionsRevoke(sessionId: String) async throws -> CloudClientSessionsRevokeResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/sessions/\(serializePathParameter(sessionId, PathParameterSpec(name: "sessionId", style: "simple", explode: false)))/revoke"), body: nil, responseType: CloudClientSessionsRevokeResponse.self)
    }

    /// Revoke the current user session
    public func clientLogout() async throws -> CloudClientLogoutResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/logout"), body: nil, responseType: CloudClientLogoutResponse.self)
    }

    /// List application game rooms
    public func gameRoomsList(pageSize: Int? = nil, cursor: String? = nil, status: String? = nil) async throws -> CloudGameRoomsListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "cursor", value: cursor, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "status", value: status, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/game_rooms"), query), responseType: CloudGameRoomsListResponse.self)
    }

    /// Create an application game room
    public func gameRoomsCreate(body: CloudCreateGameRoomRequest) async throws -> CloudGameRoomsCreateResponse201? {
        return try await client.post(ApiPaths.imPath("/cloud/game_rooms"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudGameRoomsCreateResponse201.self)
    }

    /// Retrieve an application game room
    public func gameRoomsRetrieve(roomId: String) async throws -> CloudGameRoomsRetrieveResponse? {
        return try await client.get(ApiPaths.imPath("/cloud/game_rooms/\(serializePathParameter(roomId, PathParameterSpec(name: "roomId", style: "simple", explode: false)))"), responseType: CloudGameRoomsRetrieveResponse.self)
    }

    /// Update an application game room
    public func gameRoomsUpdate(roomId: String, body: CloudUpdateGameRoomRequest) async throws -> CloudGameRoomsUpdateResponse? {
        return try await client.patch(ApiPaths.imPath("/cloud/game_rooms/\(serializePathParameter(roomId, PathParameterSpec(name: "roomId", style: "simple", explode: false)))"), body: body, params: nil, headers: nil, contentType: "application/json", responseType: CloudGameRoomsUpdateResponse.self)
    }

    /// Dissolve an application game room
    public func gameRoomsDelete(roomId: String) async throws -> Void {
        _ = try await client.delete(ApiPaths.imPath("/cloud/game_rooms/\(serializePathParameter(roomId, PathParameterSpec(name: "roomId", style: "simple", explode: false)))"))
    }

    /// List active application game rooms
    public func clientGameRoomsList(pageSize: Int? = nil, cursor: String? = nil) async throws -> CloudClientGameRoomsListResponse? {
        let query = buildQueryString([
            QueryParameterSpec(name: "page_size", value: pageSize, style: "form", explode: true, allowReserved: false, contentType: nil),
            QueryParameterSpec(name: "cursor", value: cursor, style: "form", explode: true, allowReserved: false, contentType: nil)
        ])
        return try await client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/game_rooms"), query), responseType: CloudClientGameRoomsListResponse.self)
    }

    /// Join a game room
    public func clientGameRoomsJoin(roomId: String) async throws -> CloudClientGameRoomsJoinResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/game_rooms/\(serializePathParameter(roomId, PathParameterSpec(name: "roomId", style: "simple", explode: false)))/join"), body: nil, responseType: CloudClientGameRoomsJoinResponse.self)
    }

    /// Leave a game room
    public func clientGameRoomsLeave(roomId: String) async throws -> CloudClientGameRoomsLeaveResponse? {
        return try await client.post(ApiPaths.imPath("/cloud/client/game_rooms/\(serializePathParameter(roomId, PathParameterSpec(name: "roomId", style: "simple", explode: false)))/leave"), body: nil, responseType: CloudClientGameRoomsLeaveResponse.self)
    }

    private struct PathParameterSpec {
        let name: String
        let style: String
        let explode: Bool
    }

    private func serializePathParameter(_ value: Any?, _ spec: PathParameterSpec) -> String {
        guard let value else { return "" }
        let style = spec.style.isEmpty ? "simple" : spec.style
        if let array = value as? [Any] {
            return serializePathArray(spec.name, array, style, spec.explode)
        }
        if let object = value as? [String: Any] {
            return serializePathObject(spec.name, object, style, spec.explode)
        }
        return pathPrimitivePrefix(spec.name, style) + pathEncode(String(describing: value))
    }

    private func serializePathArray(_ name: String, _ values: [Any], _ style: String, _ explode: Bool) -> String {
        let serialized = values.map { pathEncode(String(describing: $0)) }
        if serialized.isEmpty { return pathPrefix(name, style) }
        if style == "matrix" {
            if explode {
                return serialized.map { ";\(name)=\($0)" }.joined()
            }
            return ";\(name)=" + serialized.joined(separator: ",")
        }
        let separator = explode ? "." : ","
        return pathPrefix(name, style) + serialized.joined(separator: separator)
    }

    private func serializePathObject(_ name: String, _ values: [String: Any], _ style: String, _ explode: Bool) -> String {
        var entries: [String] = []
        var exploded: [String] = []
        for (key, value) in values {
            let escapedKey = pathEncode(key)
            let escapedValue = pathEncode(String(describing: value))
            if explode {
                if style == "matrix" {
                    exploded.append(";\(escapedKey)=\(escapedValue)")
                } else {
                    exploded.append("\(escapedKey)=\(escapedValue)")
                }
            } else {
                entries.append(escapedKey)
                entries.append(escapedValue)
            }
        }
        if style == "matrix" {
            if explode {
                return exploded.joined()
            }
            return ";\(name)=" + entries.joined(separator: ",")
        }
        if explode {
            let separator = style == "label" ? "." : ","
            return pathPrefix(name, style) + exploded.joined(separator: separator)
        }
        return pathPrefix(name, style) + entries.joined(separator: ",")
    }

    private func pathPrefix(_ name: String, _ style: String) -> String {
        if style == "label" { return "." }
        if style == "matrix" { return ";\(name)" }
        return ""
    }

    private func pathPrimitivePrefix(_ name: String, _ style: String) -> String {
        style == "matrix" ? ";\(name)=" : pathPrefix(name, style)
    }

    private func pathEncode(_ value: String) -> String {
        value.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? value
    }

    private struct QueryParameterSpec {
        let name: String
        let value: Any?
        let style: String
        let explode: Bool
        let allowReserved: Bool
        let contentType: String?
    }

    private func buildQueryString(_ parameters: [QueryParameterSpec]) -> String {
        var pairs: [String] = []
        for parameter in parameters {
            appendSerializedParameter(&pairs, parameter)
        }
        return pairs.joined(separator: "&")
    }

    private func appendSerializedParameter(_ pairs: inout [String], _ parameter: QueryParameterSpec) {
        guard let value = parameter.value else { return }
        if let contentType = parameter.contentType, !contentType.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            let data = (try? JSONSerialization.data(withJSONObject: value, options: [])) ?? Data(String(describing: value).utf8)
            let json = String(data: data, encoding: .utf8) ?? String(describing: value)
            pairs.append("\(urlEncode(parameter.name))=\(encodeQueryValue(json, allowReserved: parameter.allowReserved))")
            return
        }

        let style = parameter.style.isEmpty ? "form" : parameter.style
        if style == "deepObject", let object = value as? [String: Any] {
            appendDeepObjectParameter(&pairs, name: parameter.name, values: object, allowReserved: parameter.allowReserved)
        } else if let array = value as? [Any] {
            appendArrayParameter(&pairs, name: parameter.name, values: array, style: style, explode: parameter.explode, allowReserved: parameter.allowReserved)
        } else if let object = value as? [String: Any] {
            appendObjectParameter(&pairs, name: parameter.name, values: object, style: style, explode: parameter.explode, allowReserved: parameter.allowReserved)
        } else {
            pairs.append("\(urlEncode(parameter.name))=\(encodeQueryValue(String(describing: value), allowReserved: parameter.allowReserved))")
        }
    }

    private func appendArrayParameter(
        _ pairs: inout [String],
        name: String,
        values: [Any],
        style: String,
        explode: Bool,
        allowReserved: Bool
    ) {
        let serialized = values.map { String(describing: $0) }
        guard !serialized.isEmpty else { return }
        if style == "form" && explode {
            for item in serialized {
                pairs.append("\(urlEncode(name))=\(encodeQueryValue(item, allowReserved: allowReserved))")
            }
            return
        }
        pairs.append("\(urlEncode(name))=\(encodeQueryValue(serialized.joined(separator: ","), allowReserved: allowReserved))")
    }

    private func appendObjectParameter(
        _ pairs: inout [String],
        name: String,
        values: [String: Any],
        style: String,
        explode: Bool,
        allowReserved: Bool
    ) {
        var serialized: [String] = []
        for (key, value) in values {
            if style == "form" && explode {
                pairs.append("\(urlEncode(key))=\(encodeQueryValue(String(describing: value), allowReserved: allowReserved))")
            } else {
                serialized.append(key)
                serialized.append(String(describing: value))
            }
        }
        if !serialized.isEmpty {
            pairs.append("\(urlEncode(name))=\(encodeQueryValue(serialized.joined(separator: ","), allowReserved: allowReserved))")
        }
    }

    private func appendDeepObjectParameter(_ pairs: inout [String], name: String, values: [String: Any], allowReserved: Bool) {
        for (key, value) in values {
            pairs.append("\(urlEncode("\(name)[\(key)]"))=\(encodeQueryValue(String(describing: value), allowReserved: allowReserved))")
        }
    }

    private func encodeQueryValue(_ value: String, allowReserved: Bool) -> String {
        var encoded = urlEncode(value)
        if !allowReserved { return encoded }
        [
            "%3A": ":", "%2F": "/", "%3F": "?", "%23": "#",
            "%5B": "[", "%5D": "]", "%40": "@", "%21": "!",
            "%24": "$", "%26": "&", "%27": "'", "%28": "(",
            "%29": ")", "%2A": "*", "%2B": "+", "%2C": ",",
            "%3B": ";", "%3D": "=",
        ].forEach { encoded = encoded.replacingOccurrences(of: $0.key, with: $0.value) }
        return encoded
    }

    private func urlEncode(_ value: String) -> String {
        value.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? value
    }

}
