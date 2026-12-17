package com.sdkwork.im.sdk.generated

data class CloudCreateUserRequest(
    val userId: String,
    val nickname: String? = null,
    val avatarUrl: String? = null,
    val gender: String? = null,
    val profile: Map<String, Any>? = null,
    val customFields: Map<String, Any>? = null,
    val tags: List<String>? = null,
    val platformUserId: String? = null
)
