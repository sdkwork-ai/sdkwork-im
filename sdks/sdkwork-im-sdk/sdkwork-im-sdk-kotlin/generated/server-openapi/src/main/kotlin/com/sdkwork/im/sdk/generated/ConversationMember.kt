package com.sdkwork.im.sdk.generated

data class ConversationMember(
    val tenantId: String,
    val conversationId: String,
    val memberId: String,
    val principalId: String,
    val principalKind: String,
    val role: String,
    val state: String,
    val joinedAt: String,
    val invitedBy: String? = null,
    val removedAt: String? = null,
    val attributes: Map<String, String>? = null
)
