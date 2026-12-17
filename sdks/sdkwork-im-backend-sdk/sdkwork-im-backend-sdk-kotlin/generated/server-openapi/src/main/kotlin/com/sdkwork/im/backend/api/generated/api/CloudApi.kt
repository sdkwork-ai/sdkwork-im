package com.sdkwork.im.backend.api.generated.api

import com.fasterxml.jackson.core.type.TypeReference
import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.module.kotlin.registerKotlinModule
import com.sdkwork.im.backend.api.generated.*
import com.sdkwork.im.backend.api.generated.http.HttpClient

class CloudApi(private val client: HttpClient) {

    /** List tenant applications */
    suspend fun backendApplicationsList(pageSize: Int? = null, cursor: String? = null): CloudBackendApplicationsListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications"), query))
        return client.convertValue(raw, object : TypeReference<CloudBackendApplicationsListResponse>() {})
    }

    /** Create an IM application */
    suspend fun backendApplicationsCreate(body: CloudCreateApplicationRequest): CloudBackendApplicationsCreateResponse201? {
        val raw = client.post(ApiPaths.backendPath("/admin/cloud/applications"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudBackendApplicationsCreateResponse201>() {})
    }

    /** Retrieve an IM application */
    suspend fun backendApplicationsRetrieve(applicationId: String): CloudBackendApplicationsRetrieveResponse? {
        val raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}"))
        return client.convertValue(raw, object : TypeReference<CloudBackendApplicationsRetrieveResponse>() {})
    }

    /** Update an IM application */
    suspend fun backendApplicationsUpdate(applicationId: String, body: CloudUpdateApplicationRequest): CloudBackendApplicationsUpdateResponse? {
        val raw = client.patch(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudBackendApplicationsUpdateResponse>() {})
    }

    /** List application environments */
    suspend fun backendEnvironmentsList(applicationId: String): CloudBackendEnvironmentsListResponse? {
        val raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments"))
        return client.convertValue(raw, object : TypeReference<CloudBackendEnvironmentsListResponse>() {})
    }

    /** List environment credentials (masked) */
    suspend fun backendCredentialsList(applicationId: String, environment: String): CloudBackendCredentialsListResponse? {
        val raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/credentials"))
        return client.convertValue(raw, object : TypeReference<CloudBackendCredentialsListResponse>() {})
    }

    /** Create a client credential or server key */
    suspend fun backendCredentialsCreate(applicationId: String, environment: String, body: CloudCreateCredentialRequest): CloudBackendCredentialsCreateResponse201? {
        val raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/credentials"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudBackendCredentialsCreateResponse201>() {})
    }

    /** Revoke an environment credential */
    suspend fun backendCredentialsRevoke(applicationId: String, environment: String, credentialId: String): CloudBackendCredentialsRevokeResponse? {
        val raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/credentials/${serializePathParameter(credentialId, PathParameterSpec("credentialId", "simple", false))}/revoke"), null)
        return client.convertValue(raw, object : TypeReference<CloudBackendCredentialsRevokeResponse>() {})
    }

    /** Rotate an environment credential */
    suspend fun backendCredentialsRotate(applicationId: String, environment: String, credentialId: String): CloudBackendCredentialsRotateResponse? {
        val raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/credentials/${serializePathParameter(credentialId, PathParameterSpec("credentialId", "simple", false))}/rotate"), null)
        return client.convertValue(raw, object : TypeReference<CloudBackendCredentialsRotateResponse>() {})
    }

    /** List environment application users */
    suspend fun backendUsersList(applicationId: String, environment: String, pageSize: Int? = null, cursor: String? = null, status: String? = null): CloudBackendUsersListResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("page_size", pageSize, "form", true, false, null),
            QueryParameterSpec("cursor", cursor, "form", true, false, null),
            QueryParameterSpec("status", status, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/users"), query))
        return client.convertValue(raw, object : TypeReference<CloudBackendUsersListResponse>() {})
    }

    /** Create an environment application user */
    suspend fun backendUsersCreate(applicationId: String, environment: String, body: CloudCreateUserRequest): CloudBackendUsersCreateResponse201? {
        val raw = client.post(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/users"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudBackendUsersCreateResponse201>() {})
    }

    /** Retrieve an environment application user */
    suspend fun backendUsersRetrieve(applicationId: String, environment: String, userId: String): CloudBackendUsersRetrieveResponse? {
        val raw = client.get(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/users/${serializePathParameter(userId, PathParameterSpec("userId", "simple", false))}"))
        return client.convertValue(raw, object : TypeReference<CloudBackendUsersRetrieveResponse>() {})
    }

    /** Update an environment application user */
    suspend fun backendUsersUpdate(applicationId: String, environment: String, userId: String, body: CloudUpdateUserRequest): CloudBackendUsersUpdateResponse? {
        val raw = client.patch(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/users/${serializePathParameter(userId, PathParameterSpec("userId", "simple", false))}"), body, null, null, "application/json")
        return client.convertValue(raw, object : TypeReference<CloudBackendUsersUpdateResponse>() {})
    }

    /** Retrieve environment usage for a calendar month */
    suspend fun backendUsageRetrieve(applicationId: String, environment: String, period: String? = null): CloudBackendUsageRetrieveResponse? {
        val query = buildQueryString(listOf(
            QueryParameterSpec("period", period, "form", true, false, null)
        ))
        val raw = client.get(ApiPaths.appendQueryString(ApiPaths.backendPath("/admin/cloud/applications/${serializePathParameter(applicationId, PathParameterSpec("applicationId", "simple", false))}/environments/${serializePathParameter(environment, PathParameterSpec("environment", "simple", false))}/usage"), query))
        return client.convertValue(raw, object : TypeReference<CloudBackendUsageRetrieveResponse>() {})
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
