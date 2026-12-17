package com.sdkwork.im.sdk.generated

data class SocialUserSearchResult(
    val tenantId: String,
    val userId: String,
    val chatId: String,
    val displayName: String,
    val relationshipState: String,
    val avatarUrl: String? = null,
    val email: String? = null,
    val phone: String? = null,
    val metadata: Map<String, Any>? = null
)
