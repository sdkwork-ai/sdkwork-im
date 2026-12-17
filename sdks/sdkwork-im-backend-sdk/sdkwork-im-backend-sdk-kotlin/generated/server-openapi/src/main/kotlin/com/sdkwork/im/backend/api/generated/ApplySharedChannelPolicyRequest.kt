package com.sdkwork.im.backend.api.generated

data class ApplySharedChannelPolicyRequest(
    val appliedAt: String,
    val channelId: String,
    val connectionId: String,
    val conversationId: String? = null,
    val eventId: String,
    val historyVisibility: String,
    val policyId: String,
    val policyVersion: String
)
