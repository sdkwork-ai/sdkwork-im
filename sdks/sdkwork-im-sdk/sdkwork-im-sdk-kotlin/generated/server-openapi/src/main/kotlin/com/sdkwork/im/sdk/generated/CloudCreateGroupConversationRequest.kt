package com.sdkwork.im.sdk.generated

data class CloudCreateGroupConversationRequest(
    val name: String,
    val memberUserIds: List<String>,
    val maxMembers: String? = null,
    val avatarUrl: String? = null,
    val ownerUserId: String? = null
)
