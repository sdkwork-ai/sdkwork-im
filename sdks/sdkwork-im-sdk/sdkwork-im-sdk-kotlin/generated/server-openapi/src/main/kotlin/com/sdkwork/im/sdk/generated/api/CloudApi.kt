package com.sdkwork.im.sdk.generated.api

import com.fasterxml.jackson.core.type.TypeReference
import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.module.kotlin.registerKotlinModule
import com.sdkwork.im.sdk.generated.*
import com.sdkwork.im.sdk.generated.http.HttpClient

class CloudApi(private val client: HttpClient) {

    /** List application users */
    suspend fun usersList(pageSize: Int? = null, cursor: String? = null, status: String? = null): CloudUsersListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null),
            QueryParameterSpec("status", status, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/users"), query))
        return client.convertValue(raw, object : TypeReference<CloudUsersListResponse>() {})
    }

    /** Create an application user */
    suspend fun usersCreate(body: CloudCreateUserRequest): CloudUsersCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/users"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudUsersCreateResponse201>() {})
    }

    /** Retrieve an application user */
    suspend fun usersRetrieve(userId: String): CloudUsersRetrieveResponse? {
        val raw = client.get(ApiPaths.imPath("/cloud/users/${serializePathParameter(userId, PathParameterSpec("userId", "simple", false))}"))
        return client.convertValue(raw, object : TypeReference<CloudUsersRetrieveResponse>() {})
    }

    /** Update an application user */
    suspend fun usersUpdate(userId: String, body: CloudUpdateUserRequest): CloudUsersUpdateResponse? {
        val raw = client.patch(ApiPaths.imPath("/cloud/users/${serializePathParameter(userId, PathParameterSpec("userId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudUsersUpdateResponse>() {})
    }

    /** Issue an application user login token */
    suspend fun usersTokensCreate(userId: String, body: CloudIssueTokenRequest): CloudUsersTokensCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/users/${serializePathParameter(userId, PathParameterSpec("userId", "simple", false))}/tokens"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudUsersTokensCreateResponse201>() {})
    }

    /** Retrieve an application conversation */
    suspend fun conversationsRetrieve(conversationId: String): CloudConversationsRetrieveResponse? {
        val raw = client.get(ApiPaths.imPath("/cloud/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}"))
        return client.convertValue(raw, object : TypeReference<CloudConversationsRetrieveResponse>() {})
    }

    /** List application conversation messages */
    suspend fun messagesList(conversationId: String, pageSize: Int? = null, beforeSeq: String? = null, afterSeq: String? = null): CloudMessagesListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("before_seq", beforeSeq, "form", true, false, null),
            QueryParameterSpec("after_seq", afterSeq, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/messages"), query))
        return client.convertValue(raw, object : TypeReference<CloudMessagesListResponse>() {})
    }

    /** Send a message as the application or an application user */
    suspend fun messagesCreate(conversationId: String, body: CloudSendMessageRequest): CloudMessagesCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/messages"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudMessagesCreateResponse201>() {})
    }

    /** Create an application group conversation */
    suspend fun groupsCreate(body: CloudCreateGroupConversationRequest): CloudGroupsCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/conversations/groups"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudGroupsCreateResponse201>() {})
    }

    /** Retrieve application usage for a calendar month */
    suspend fun usageRetrieve(period: String? = null): CloudUsageRetrieveResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("period", period, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/usage"), query))
        return client.convertValue(raw, object : TypeReference<CloudUsageRetrieveResponse>() {})
    }

    /** Retrieve the current application user */
    suspend fun clientMeRetrieve(): CloudClientMeRetrieveResponse? {
        val raw = client.get(ApiPaths.imPath("/cloud/client/me"))
        return client.convertValue(raw, object : TypeReference<CloudClientMeRetrieveResponse>() {})
    }

    /** Create or reuse a direct conversation */
    suspend fun clientDirectConversationsCreate(body: CloudCreateDirectConversationRequest): CloudClientDirectConversationsCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/direct"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientDirectConversationsCreateResponse201>() {})
    }

    /** Create a group conversation */
    suspend fun clientGroupConversationsCreate(body: CloudCreateGroupConversationRequest): CloudClientGroupConversationsCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/groups"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientGroupConversationsCreateResponse201>() {})
    }

    /** List the current user inbox */
    suspend fun clientConversationsList(pageSize: Int? = null, cursor: String? = null): CloudClientConversationsListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations"), query))
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsListResponse>() {})
    }

    /** Retrieve a conversation */
    suspend fun clientConversationsRetrieve(conversationId: String): CloudClientConversationsRetrieveResponse? {
        val raw = client.get(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}"))
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsRetrieveResponse>() {})
    }

    /** Update group conversation metadata */
    suspend fun clientConversationsUpdate(conversationId: String, body: CloudUpdateConversationRequest): CloudClientConversationsUpdateResponse? {
        val raw = client.patch(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsUpdateResponse>() {})
    }

    /** List conversation history */
    suspend fun clientMessagesList(conversationId: String, pageSize: Int? = null, beforeSeq: String? = null, afterSeq: String? = null): CloudClientMessagesListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("before_seq", beforeSeq, "form", true, false, null),
            QueryParameterSpec("after_seq", afterSeq, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/messages"), query))
        return client.convertValue(raw, object : TypeReference<CloudClientMessagesListResponse>() {})
    }

    /** Send a message as the current user */
    suspend fun clientMessagesCreate(conversationId: String, body: CloudSendMessageRequest): CloudClientMessagesCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/messages"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientMessagesCreateResponse201>() {})
    }

    /** Edit a message sent by the current user */
    suspend fun clientMessagesUpdate(conversationId: String, messageId: String, body: CloudEditMessageRequest): CloudClientMessagesUpdateResponse? {
        val raw = client.patch(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/messages/${serializePathParameter(messageId, PathParameterSpec("messageId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientMessagesUpdateResponse>() {})
    }

    /** Recall a message */
    suspend fun clientMessagesRecall(conversationId: String, messageId: String): CloudClientMessagesRecallResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/messages/${serializePathParameter(messageId, PathParameterSpec("messageId", "simple", false))}/recall"), null)
        return client.convertValue(raw, object : TypeReference<CloudClientMessagesRecallResponse>() {})
    }

    /** Mark a conversation read through a sequence */
    suspend fun clientConversationsRead(conversationId: String, body: CloudMarkReadRequest): CloudClientConversationsReadResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/read"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsReadResponse>() {})
    }

    /** List conversation members */
    suspend fun clientMembersList(conversationId: String, pageSize: Int? = null, cursor: String? = null): CloudClientMembersListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/members"), query))
        return client.convertValue(raw, object : TypeReference<CloudClientMembersListResponse>() {})
    }

    /** Add group conversation members */
    suspend fun clientMembersCreate(conversationId: String, body: CloudAddMembersRequest): CloudClientMembersCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/members"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientMembersCreateResponse201>() {})
    }

    /** Remove a group conversation member */
    suspend fun clientMembersDelete(conversationId: String, userId: String): Unit {
        client.delete(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/members/${serializePathParameter(userId, PathParameterSpec("userId", "simple", false))}"))
    }

    /** Update a conversation member */
    suspend fun clientMembersUpdate(conversationId: String, userId: String, body: CloudUpdateMemberRequest): CloudClientMembersUpdateResponse? {
        val raw = client.patch(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/members/${serializePathParameter(userId, PathParameterSpec("userId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientMembersUpdateResponse>() {})
    }

    /** Leave a conversation */
    suspend fun clientConversationsLeave(conversationId: String): CloudClientConversationsLeaveResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/leave"), null)
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsLeaveResponse>() {})
    }

    /** Dissolve a group conversation */
    suspend fun clientConversationsDissolve(conversationId: String): CloudClientConversationsDissolveResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/dissolve"), null)
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsDissolveResponse>() {})
    }

    /** Transfer group ownership */
    suspend fun clientConversationsTransfer(conversationId: String, body: CloudTransferOwnerRequest): CloudClientConversationsTransferResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/transfer"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsTransferResponse>() {})
    }

    /** Update per-user conversation preferences */
    suspend fun clientConversationsPreferencesUpdate(conversationId: String, body: CloudConversationPreferencesRequest): CloudClientConversationsPreferencesUpdateResponse? {
        val raw = client.put(ApiPaths.imPath("/cloud/client/conversations/${serializePathParameter(conversationId, PathParameterSpec("conversationId", "simple", false))}/preferences"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudClientConversationsPreferencesUpdateResponse>() {})
    }

    /** List per-user sync events after a sequence */
    suspend fun clientSyncList(since: String? = null, pageSize: Int? = null): CloudClientSyncListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("since", since, "form", true, false, null),
            QueryParameterSpec("page_size", pageSize, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/sync"), query))
        return client.convertValue(raw, object : TypeReference<CloudClientSyncListResponse>() {})
    }

    /** List the current user devices */
    suspend fun clientMeDevicesList(): CloudClientMeDevicesListResponse? {
        val raw = client.get(ApiPaths.imPath("/cloud/client/me/devices"))
        return client.convertValue(raw, object : TypeReference<CloudClientMeDevicesListResponse>() {})
    }

    /** Revoke a user device and its sessions */
    suspend fun clientMeDevicesDelete(deviceId: String): Unit {
        client.delete(ApiPaths.imPath("/cloud/client/me/devices/${serializePathParameter(deviceId, PathParameterSpec("deviceId", "simple", false))}"))
    }

    /** Revoke a user session */
    suspend fun clientSessionsRevoke(sessionId: String): CloudClientSessionsRevokeResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/sessions/${serializePathParameter(sessionId, PathParameterSpec("sessionId", "simple", false))}/revoke"), null)
        return client.convertValue(raw, object : TypeReference<CloudClientSessionsRevokeResponse>() {})
    }

    /** Revoke the current user session */
    suspend fun clientLogout(): CloudClientLogoutResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/logout"), null)
        return client.convertValue(raw, object : TypeReference<CloudClientLogoutResponse>() {})
    }

    /** List application game rooms */
    suspend fun gameRoomsList(pageSize: Int? = null, cursor: String? = null, status: String? = null): CloudGameRoomsListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null),
            QueryParameterSpec("status", status, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/game_rooms"), query))
        return client.convertValue(raw, object : TypeReference<CloudGameRoomsListResponse>() {})
    }

    /** Create an application game room */
    suspend fun gameRoomsCreate(body: CloudCreateGameRoomRequest): CloudGameRoomsCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/cloud/game_rooms"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudGameRoomsCreateResponse201>() {})
    }

    /** Retrieve an application game room */
    suspend fun gameRoomsRetrieve(roomId: String): CloudGameRoomsRetrieveResponse? {
        val raw = client.get(ApiPaths.imPath("/cloud/game_rooms/${serializePathParameter(roomId, PathParameterSpec("roomId", "simple", false))}"))
        return client.convertValue(raw, object : TypeReference<CloudGameRoomsRetrieveResponse>() {})
    }

    /** Update an application game room */
    suspend fun gameRoomsUpdate(roomId: String, body: CloudUpdateGameRoomRequest): CloudGameRoomsUpdateResponse? {
        val raw = client.patch(ApiPaths.imPath("/cloud/game_rooms/${serializePathParameter(roomId, PathParameterSpec("roomId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudGameRoomsUpdateResponse>() {})
    }

    /** Dissolve an application game room */
    suspend fun gameRoomsDelete(roomId: String): Unit {
        client.delete(ApiPaths.imPath("/cloud/game_rooms/${serializePathParameter(roomId, PathParameterSpec("roomId", "simple", false))}"))
    }

    /** List active application game rooms */
    suspend fun clientGameRoomsList(pageSize: Int? = null, cursor: String? = null): CloudClientGameRoomsListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/cloud/client/game_rooms"), query))
        return client.convertValue(raw, object : TypeReference<CloudClientGameRoomsListResponse>() {})
    }

    /** Join a game room */
    suspend fun clientGameRoomsJoin(roomId: String): CloudClientGameRoomsJoinResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/game_rooms/${serializePathParameter(roomId, PathParameterSpec("roomId", "simple", false))}/join"), null)
        return client.convertValue(raw, object : TypeReference<CloudClientGameRoomsJoinResponse>() {})
    }

    /** Leave a game room */
    suspend fun clientGameRoomsLeave(roomId: String): CloudClientGameRoomsLeaveResponse? {
        val raw = client.post(ApiPaths.imPath("/cloud/client/game_rooms/${serializePathParameter(roomId, PathParameterSpec("roomId", "simple", false))}/leave"), null)
        return client.convertValue(raw, object : TypeReference<CloudClientGameRoomsLeaveResponse>() {})
    }

    private data class PathParameterSpec(val name: String, val style: String, val explode: Boolean)

    private fun serializePathParameter(value: Any?, spec: PathParameterSpec): String {
        if (value == null) return ""
        val style = spec.style.ifBlank { "simple" }
        return when (value) {
            is Iterable<*> -> serializePathArray(spec.name, value, style, spec.explode)
            is Map<*, *> -> serializePathObject(spec.name, value, style, spec.explode)
            else -> pathPrimitivePrefix(spec.name, style) + pathEncode(value.toString())
        }
    }

    private fun serializePathArray(name: String, values: Iterable<*>, style: String, explode: Boolean): String {
        val serialized = values.mapNotNull { it?.toString()?.let(::pathEncode) }
        if (serialized.isEmpty()) return pathPrefix(name, style)
        if (style == "matrix") {
            if (explode) {
                return serialized.joinToString("") { ";$name=$it" }
            }
            return ";$name=" + serialized.joinToString(",")
        }
        val separator = if (explode) "." else ","
        return pathPrefix(name, style) + serialized.joinToString(separator)
    }

    private fun serializePathObject(name: String, values: Map<*, *>, style: String, explode: Boolean): String {
        val entries = mutableListOf<String>()
        val exploded = mutableListOf<String>()
        values.forEach { (key, value) ->
            if (value == null) return@forEach
            val escapedKey = pathEncode(key.toString())
            val escapedValue = pathEncode(value.toString())
            if (explode) {
                if (style == "matrix") {
                    exploded += ";$escapedKey=$escapedValue"
                } else {
                    exploded += "$escapedKey=$escapedValue"
                }
            } else {
                entries += escapedKey
                entries += escapedValue
            }
        }
        if (style == "matrix") {
            if (explode) return exploded.joinToString("")
            return ";$name=" + entries.joinToString(",")
        }
        if (explode) {
            val separator = if (style == "label") "." else ","
            return pathPrefix(name, style) + exploded.joinToString(separator)
        }
        return pathPrefix(name, style) + entries.joinToString(",")
    }

    private fun pathPrefix(name: String, style: String): String {
        return when (style) {
            "label" -> "."
            "matrix" -> ";$name"
            else -> ""
        }
    }

    private fun pathPrimitivePrefix(name: String, style: String): String {
        return if (style == "matrix") ";$name=" else pathPrefix(name, style)
    }

    private fun pathEncode(value: String): String {
        return java.net.URLEncoder.encode(value, java.nio.charset.StandardCharsets.UTF_8).replace("+", "%20")
    }

    private data class QueryParameterSpec(
        val name: String,
        val value: Any?,
        val style: String,
        val explode: Boolean,
        val allowReserved: Boolean,
        val contentType: String?,
    )

    private val queryObjectMapper = ObjectMapper().registerKotlinModule()

    private fun buildQueryString(parameters: List<QueryParameterSpec>): String {
        val pairs = mutableListOf<String>()
        parameters.forEach { appendSerializedParameter(pairs, it) }
        return pairs.joinToString("&")
    }

    private fun appendSerializedParameter(pairs: MutableList<String>, parameter: QueryParameterSpec) {
        val value = parameter.value ?: return
        if (!parameter.contentType.isNullOrBlank()) {
            val json = queryObjectMapper.writeValueAsString(value)
            pairs += urlEncode(parameter.name) + "=" + encodeQueryValue(json, parameter.allowReserved)
            return
        }

        val style = parameter.style.ifBlank { "form" }
        when (value) {
            is Iterable<*> -> appendArrayParameter(pairs, parameter.name, value, style, parameter.explode, parameter.allowReserved)
            is Map<*, *> -> if (style == "deepObject") {
                appendDeepObjectParameter(pairs, parameter.name, value, parameter.allowReserved)
            } else {
                appendObjectParameter(pairs, parameter.name, value, style, parameter.explode, parameter.allowReserved)
            }
            else -> pairs += urlEncode(parameter.name) + "=" + encodeQueryValue(value.toString(), parameter.allowReserved)
        }
    }

    private fun appendArrayParameter(
        pairs: MutableList<String>,
        name: String,
        values: Iterable<*>,
        style: String,
        explode: Boolean,
        allowReserved: Boolean,
    ) {
        val serialized = values.mapNotNull { it?.toString() }
        if (serialized.isEmpty()) return
        if (style == "form" && explode) {
            serialized.forEach { pairs += urlEncode(name) + "=" + encodeQueryValue(it, allowReserved) }
            return
        }
        pairs += urlEncode(name) + "=" + encodeQueryValue(serialized.joinToString(","), allowReserved)
    }

    private fun appendObjectParameter(
        pairs: MutableList<String>,
        name: String,
        values: Map<*, *>,
        style: String,
        explode: Boolean,
        allowReserved: Boolean,
    ) {
        val serialized = mutableListOf<String>()
        values.forEach { (key, value) ->
            if (value == null) return@forEach
            if (style == "form" && explode) {
                pairs += urlEncode(key.toString()) + "=" + encodeQueryValue(value.toString(), allowReserved)
            } else {
                serialized += key.toString()
                serialized += value.toString()
            }
        }
        if (serialized.isNotEmpty()) {
            pairs += urlEncode(name) + "=" + encodeQueryValue(serialized.joinToString(","), allowReserved)
        }
    }

    private fun appendDeepObjectParameter(pairs: MutableList<String>, name: String, values: Map<*, *>, allowReserved: Boolean) {
        values.forEach { (key, value) ->
            if (value != null) {
                pairs += urlEncode("$name[$key]") + "=" + encodeQueryValue(value.toString(), allowReserved)
            }
        }
    }

    private fun encodeQueryValue(value: String, allowReserved: Boolean): String {
        var encoded = urlEncode(value)
        if (!allowReserved) return encoded
        mapOf(
            "%3A" to ":", "%2F" to "/", "%3F" to "?", "%23" to "#",
            "%5B" to "[", "%5D" to "]", "%40" to "@", "%21" to "!",
            "%24" to "$", "%26" to "&", "%27" to "'", "%28" to "(",
            "%29" to ")", "%2A" to "*", "%2B" to "+", "%2C" to ",",
            "%3B" to ";", "%3D" to "=",
        ).forEach { (escaped, reserved) -> encoded = encoded.replace(escaped, reserved) }
        return encoded
    }

    private fun urlEncode(value: String): String {
        return java.net.URLEncoder.encode(value, java.nio.charset.StandardCharsets.UTF_8)
    }

}
