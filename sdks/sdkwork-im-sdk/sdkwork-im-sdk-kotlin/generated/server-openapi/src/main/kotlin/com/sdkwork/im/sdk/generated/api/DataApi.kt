package com.sdkwork.im.sdk.generated.api

import com.fasterxml.jackson.core.type.TypeReference
import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.module.kotlin.registerKotlinModule
import com.sdkwork.im.sdk.generated.*
import com.sdkwork.im.sdk.generated.http.HttpClient

class DataApi(private val client: HttpClient) {

    /** List data channels visible to the caller with cursor pagination */
    suspend fun channelsList(pageSize: Int? = null, cursor: String? = null): DataChannelsListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/data/channels"), query))
        return client.convertValue(raw, object : TypeReference<DataChannelsListResponse>() {})
    }

    /** Create a direct, group, or broadcast data channel */
    suspend fun channelsCreate(body: CreateDataChannelRequest): DataChannelsCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/data/channels"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<DataChannelsCreateResponse201>() {})
    }

    /** Retrieve one data channel visible to the caller */
    suspend fun channelsRetrieve(channelId: String): DataChannelsRetrieveResponse? {
        val raw = client.get(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}"))
        return client.convertValue(raw, object : TypeReference<DataChannelsRetrieveResponse>() {})
    }

    /** Update data channel policy for the channel owner */
    suspend fun channelsUpdate(channelId: String, body: UpdateDataChannelRequest): DataChannelsUpdateResponse? {
        val raw = client.patch(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<DataChannelsUpdateResponse>() {})
    }

    /** Delete a data channel owned by the caller */
    suspend fun channelsDelete(channelId: String): Unit {
        client.delete(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}"))
    }

    /** List members of a data channel */
    suspend fun channelsMembersList(channelId: String, pageSize: Int? = null, cursor: String? = null): DataChannelsMembersListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}/members"), query))
        return client.convertValue(raw, object : TypeReference<DataChannelsMembersListResponse>() {})
    }

    /** Add or join a data channel member */
    suspend fun channelsMembersCreate(channelId: String, body: AddDataMemberRequest): DataChannelsMembersCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}/members"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<DataChannelsMembersCreateResponse201>() {})
    }

    /** Remove a member from a data channel or leave it */
    suspend fun channelsMembersDelete(channelId: String, principalId: String): Unit {
        client.delete(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}/members/${serializePathParameter(principalId, PathParameterSpec("principalId", "simple", false))}"))
    }

    /** Pull retained data channel messages after a cursor */
    suspend fun channelsMessagesList(channelId: String, pageSize: Int? = null, cursor: String? = null): DataChannelsMessagesListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}/messages"), query))
        return client.convertValue(raw, object : TypeReference<DataChannelsMessagesListResponse>() {})
    }

    /** Publish a data message to a channel */
    suspend fun channelsMessagesCreate(channelId: String, body: PublishDataMessageRequest): DataChannelsMessagesCreateResponse201? {
        val raw = client.post(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}/messages"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<DataChannelsMessagesCreateResponse201>() {})
    }

    /** Acknowledge delivered data channel messages through a sequence */
    suspend fun channelsAck(channelId: String, body: AckDataMessagesRequest): DataChannelsAckResponse? {
        val raw = client.post(ApiPaths.imPath("/data/channels/${serializePathParameter(channelId, PathParameterSpec("channelId", "simple", false))}/ack"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<DataChannelsAckResponse>() {})
    }

    /** Retrieve data transfer runtime statistics */
    suspend fun statsRetrieve(): DataStatsRetrieveResponse? {
        val raw = client.get(ApiPaths.imPath("/data/stats"))
        return client.convertValue(raw, object : TypeReference<DataStatsRetrieveResponse>() {})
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
