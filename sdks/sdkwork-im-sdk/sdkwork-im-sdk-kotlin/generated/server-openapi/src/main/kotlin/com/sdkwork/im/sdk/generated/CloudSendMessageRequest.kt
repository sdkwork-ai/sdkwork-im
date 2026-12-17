package com.sdkwork.im.sdk.generated

data class CloudSendMessageRequest(
    val messageType: String,
    val payload: Map<String, Any>? = null,
    val clientMsgId: String? = null,
    val replyToMessageId: String? = null,
    val senderUserId: String? = null,
    val conversationId: String? = null
)
