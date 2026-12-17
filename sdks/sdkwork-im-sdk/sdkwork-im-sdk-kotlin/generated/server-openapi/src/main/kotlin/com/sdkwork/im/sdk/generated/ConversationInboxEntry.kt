package com.sdkwork.im.sdk.generated

data class ConversationInboxEntry(
    val tenantId: String,
    val conversationId: String,
    val agentHandoff: Boolean? = null,
    val conversationType: String,
    val displayName: String? = null,
    val avatarUrl: String? = null,
    val displaySource: String? = null,
    val peer: ConversationInboxPeerView? = null,
    val preferences: ConversationInboxPreferencesView? = null,
    val lastActivityAt: String,
    val lastMessageId: String? = null,
    val lastSenderId: String? = null,
    val messageCount: Int,
    val lastMessageSeq: String,
    val lastSummary: String? = null,
    val lastMessageAt: String? = null,
    val unreadCount: Int
)
