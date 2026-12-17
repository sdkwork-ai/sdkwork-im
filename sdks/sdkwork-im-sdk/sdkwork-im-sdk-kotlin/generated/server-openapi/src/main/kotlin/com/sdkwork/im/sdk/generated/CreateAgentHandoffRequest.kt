package com.sdkwork.im.sdk.generated

data class CreateAgentHandoffRequest(
    val conversationId: String,
    val targetId: String,
    val targetKind: String,
    val handoffSessionId: String,
    val handoffReason: String? = null
)
