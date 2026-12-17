package com.sdkwork.im.sdk.generated

data class DirectChat(
    val tenantId: String,
    val directChatId: String,
    val leftActorId: String,
    val rightActorId: String,
    val pairHash: String,
    val status: String,
    val conversationId: String? = null,
    val createdAt: String,
    val updatedAt: String
)
