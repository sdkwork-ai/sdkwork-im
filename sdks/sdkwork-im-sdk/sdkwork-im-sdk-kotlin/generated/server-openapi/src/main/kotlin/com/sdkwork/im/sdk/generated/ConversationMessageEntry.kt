package com.sdkwork.im.sdk.generated

data class ConversationMessageEntry(
    val tenantId: String,
    val conversationId: String,
    val messageId: String,
    val messageSeq: String,
    val summary: String? = null,
    val sender: Sender,
    val body: MessageBody,
    val messageType: String,
    val deliveryMode: String,
    val clientMsgId: String? = null,
    val streamSessionId: String? = null,
    val rtcSessionId: String? = null,
    val occurredAt: String,
    val committedAt: String? = null
)
