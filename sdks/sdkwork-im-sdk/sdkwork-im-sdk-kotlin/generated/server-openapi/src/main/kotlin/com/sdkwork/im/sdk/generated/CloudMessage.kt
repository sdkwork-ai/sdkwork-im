package com.sdkwork.im.sdk.generated

data class CloudMessage(
    val conversationId: String,
    val messageId: String,
    val messageSeq: String,
    val senderKind: String,
    val senderUserId: String,
    val clientMsgId: String? = null,
    val messageType: String,
    val payload: Map<String, Any>,
    val replyToMessageId: String? = null,
    val status: String,
    val createdAt: String,
    val updatedAt: String,
    val editedAt: String? = null,
    val recalledAt: String? = null
)
