package com.sdkwork.im.backend.api.generated

data class CloudUser(
    val userId: String,
    val nickname: String,
    val avatarUrl: String? = null,
    val gender: String,
    val profile: Map<String, Any>,
    val customFields: Map<String, Any>,
    val tags: List<String>,
    val status: String,
    val platformUserId: String? = null,
    val createdAt: String,
    val updatedAt: String,
    val lastActiveAt: String? = null,
    val deactivatedAt: String? = null
)
