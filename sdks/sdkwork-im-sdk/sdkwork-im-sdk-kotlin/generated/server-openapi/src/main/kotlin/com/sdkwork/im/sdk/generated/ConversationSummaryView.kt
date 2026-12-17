package com.sdkwork.im.sdk.generated

data class ConversationSummaryView(
    val tenantId: String,
    val conversationId: String,
    val messageCount: Int,
    val lastMessageSeq: String,
    val lastSummary: String? = null,
    val lastMessageAt: String? = null
)
