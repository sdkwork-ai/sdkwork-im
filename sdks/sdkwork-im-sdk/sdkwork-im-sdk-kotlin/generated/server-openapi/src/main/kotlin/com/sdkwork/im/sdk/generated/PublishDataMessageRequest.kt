package com.sdkwork.im.sdk.generated

data class PublishDataMessageRequest(
    val clientMessageId: String? = null,
    val deliveryClass: String? = null,
    val protocol: String? = null,
    val priority: Int? = null,
    val contentType: String? = null,
    val payload: String,
    val ttlMs: String? = null,
    val excludeDeviceId: String? = null
)
