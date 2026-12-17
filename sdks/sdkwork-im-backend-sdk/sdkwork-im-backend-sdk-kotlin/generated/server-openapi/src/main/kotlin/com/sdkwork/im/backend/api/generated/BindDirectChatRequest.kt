package com.sdkwork.im.backend.api.generated

data class BindDirectChatRequest(
    val boundAt: String,
    val conversationId: String,
    val directChatId: String,
    val eventId: String,
    val leftActorId: String,
    val rightActorId: String
)
