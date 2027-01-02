package com.sdkwork.im.sdk.generated

data class CreateDataChannelRequest(
    val name: String? = null,
    val mode: String? = null,
    val deliveryClass: String? = null,
    val allowedProtocols: List<String>? = null,
    val directPeerPrincipalId: String? = null,
    val directPeerPrincipalKind: String? = null,
    val maxMembers: Int? = null,
    val maxPayloadBytes: String? = null,
    val ttlMs: String? = null,
    val maxRetainedMessages: Int? = null,
    val metadata: Map<String, String>? = null
)
