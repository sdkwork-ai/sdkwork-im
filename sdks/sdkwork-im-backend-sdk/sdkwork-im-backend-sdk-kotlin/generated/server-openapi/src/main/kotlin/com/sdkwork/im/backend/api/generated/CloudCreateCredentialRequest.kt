package com.sdkwork.im.backend.api.generated

data class CloudCreateCredentialRequest(
    val kind: String,
    val name: String? = null,
    val scopes: List<String>? = null,
    val expiresAt: String? = null
)
