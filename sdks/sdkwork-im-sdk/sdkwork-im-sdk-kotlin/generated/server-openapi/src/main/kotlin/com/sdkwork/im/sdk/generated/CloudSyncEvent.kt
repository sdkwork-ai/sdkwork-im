package com.sdkwork.im.sdk.generated

data class CloudSyncEvent(
    val eventSeq: String,
    val eventType: String,
    val conversationId: String? = null,
    val messageId: String? = null,
    val payload: Map<String, Any>,
    val createdAt: String
)
