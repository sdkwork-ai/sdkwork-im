package com.sdkwork.im.sdk.generated

data class ContactView(
    val tenantId: String,
    val ownerUserId: String,
    val targetUserId: String,
    val displayName: String? = null,
    val avatarUrl: String? = null,
    val chatId: String? = null,
    val contactType: String,
    val relationshipState: String,
    val friendshipId: String,
    val directChatId: String? = null,
    val conversationId: String? = null,
    val establishedAt: String,
    val lastInteractionAt: String,
    val isStarred: Boolean,
    val isBlocked: Boolean,
    val remark: String? = null,
    val updatedAt: String
)
