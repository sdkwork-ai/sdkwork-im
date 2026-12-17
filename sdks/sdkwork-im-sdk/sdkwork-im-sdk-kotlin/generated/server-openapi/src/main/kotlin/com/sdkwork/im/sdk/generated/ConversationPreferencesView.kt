package com.sdkwork.im.sdk.generated

data class ConversationPreferencesView(
    val tenantId: String,
    val conversationId: String,
    val principalKind: String,
    val principalId: String,
    val isPinned: Boolean,
    val isMuted: Boolean,
    val isMarkedUnread: Boolean,
    val isHidden: Boolean,
    val updatedAt: String
)
