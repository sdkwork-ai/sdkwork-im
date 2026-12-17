package com.sdkwork.im.backend.api.generated

data class UpsertProviderBindingPolicyRequest(
    val domain: String,
    val expectedBaseVersion: String? = null,
    val pluginId: String,
    val tenantId: String? = null
)
