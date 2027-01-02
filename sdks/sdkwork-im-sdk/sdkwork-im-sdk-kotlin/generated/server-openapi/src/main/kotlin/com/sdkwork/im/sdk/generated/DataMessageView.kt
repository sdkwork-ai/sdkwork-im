package com.sdkwork.im.sdk.generated

data class DataMessageView(
    val messageId: String,
    val channelId: String,
    val seq: String,
    val senderPrincipalId: String,
    val senderPrincipalKind: String,
    val senderDeviceId: String? = null,
    val clientMessageId: String? = null,
    val deliveryClass: String,
    val protocol: String,
    val priority: Int,
    val contentType: String,
    val payload: String,
    val payloadBytes: String,
    val createdAtMs: String,
    val expiresAtMs: String? = null,
    val checksum: String
)
