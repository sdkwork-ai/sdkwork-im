package com.sdkwork.im.sdk.generated

data class UpdateDataChannelRequest(
    val name: String? = null,
    val deliveryClass: String? = null,
    val allowedProtocols: List<String>? = null,
    val ttlMs: String? = null,
    val maxRetainedMessages: Int? = null,
    val metadata: Map<String, String>? = null
)
