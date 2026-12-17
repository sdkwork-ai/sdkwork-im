package com.sdkwork.im.sdk.generated

data class MessageInteractionSummaryView(
    val tenantId: String,
    val conversationId: String,
    val messageId: String,
    val messageSeq: String,
    val totalReactionCount: Int,
    val reactionCounts: List<MessageReactionCountView>,
    val pin: MessagePinView? = null
)
