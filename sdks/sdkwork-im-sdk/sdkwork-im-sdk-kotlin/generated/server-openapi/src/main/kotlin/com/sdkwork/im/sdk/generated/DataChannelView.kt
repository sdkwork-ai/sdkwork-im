package com.sdkwork.im.sdk.generated

data class DataChannelView(
    val channelId: String,
    val tenantId: String,
    val organizationId: String,
    val name: String? = null,
    val mode: String,
    val deliveryClass: String,
    val allowedProtocols: List<String>,
    val maxMembers: Int,
    val maxPayloadBytes: String,
    val ttlMs: String,
    val maxRetainedMessages: Int,
    val createdBy: String,
    val createdAtMs: String,
    val updatedAtMs: String,
    val metadata: Map<String, String>? = null
)
