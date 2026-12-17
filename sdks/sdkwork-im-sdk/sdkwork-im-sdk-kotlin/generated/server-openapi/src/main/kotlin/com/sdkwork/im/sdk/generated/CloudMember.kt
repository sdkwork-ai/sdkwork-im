package com.sdkwork.im.sdk.generated

data class CloudMember(
    val conversationId: String,
    val userId: String,
    val role: String,
    val state: String,
    val nickname: String? = null,
    val mutedUntil: String? = null,
    val joinedAt: String? = null
)
