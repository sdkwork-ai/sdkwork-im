package com.sdkwork.im.sdk.generated

data class CloudGameRoom(
    val roomId: String,
    val conversationId: String,
    val gameId: String,
    val name: String,
    val ownerUserId: String? = null,
    val status: String,
    val memberCount: String,
    val maxMembers: String,
    val metadata: Map<String, Any>,
    val createdAt: String,
    val updatedAt: String,
    val dissolvedAt: String? = null
)
