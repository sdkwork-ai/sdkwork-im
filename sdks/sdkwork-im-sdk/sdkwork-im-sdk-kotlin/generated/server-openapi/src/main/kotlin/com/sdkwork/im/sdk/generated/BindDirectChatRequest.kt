package com.sdkwork.im.sdk.generated

data class BindDirectChatRequest(
    val conversationId: String? = null,
    val directChatId: String? = null,
    val leftActorId: String,
    val leftActorKind: String,
    val rightActorId: String,
    val rightActorKind: String
)
