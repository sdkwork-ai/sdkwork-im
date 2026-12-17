package com.sdkwork.im.backend.api.generated

data class CloudCredential(
    val credentialId: String,
    val applicationId: String,
    val environment: String,
    val kind: String,
    val name: String,
    val secretPrefix: String,
    val scopes: List<String>,
    val status: String,
    val createdBy: String,
    val createdAt: String,
    val lastUsedAt: String? = null,
    val expiresAt: String? = null,
    val revokedAt: String? = null
)
