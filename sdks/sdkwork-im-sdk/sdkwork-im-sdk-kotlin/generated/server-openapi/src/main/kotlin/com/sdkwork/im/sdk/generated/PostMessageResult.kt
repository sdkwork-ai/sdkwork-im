package com.sdkwork.im.sdk.generated

data class PostMessageResult(
    val messageId: String,
    val messageSeq: String,
    val eventId: String,
    val requestKey: String? = null,
    val deliveryStatus: String,
    val proofVersion: String? = null
)
