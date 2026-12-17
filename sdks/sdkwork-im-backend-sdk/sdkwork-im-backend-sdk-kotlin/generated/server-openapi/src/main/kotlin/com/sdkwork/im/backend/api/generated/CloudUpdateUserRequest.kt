package com.sdkwork.im.backend.api.generated

data class CloudUpdateUserRequest(
    val nickname: String? = null,
    val avatarUrl: String? = null,
    val gender: String? = null,
    val profile: Map<String, Any>? = null,
    val customFields: Map<String, Any>? = null,
    val tags: List<String>? = null,
    val status: String? = null
)
