package com.sdkwork.im.sdk.generated

data class CloudConversation(
    val conversationId: String,
    val conversationType: String,
    val name: String,
    val avatarUrl: String? = null,
    val announcement: String,
    val ownerUserId: String? = null,
    val memberCount: String,
    val maxMembers: String,
    val status: String,
    val peerUserId: String? = null,
    val lastMessageId: String? = null,
    val lastMessageSeq: String,
    val lastMessageAt: String? = null,
    val lastMessageSummary: String? = null,
    val unreadCount: String,
    val pinned: Boolean,
    val muted: Boolean,
    val createdAt: String,
    val updatedAt: String
)
