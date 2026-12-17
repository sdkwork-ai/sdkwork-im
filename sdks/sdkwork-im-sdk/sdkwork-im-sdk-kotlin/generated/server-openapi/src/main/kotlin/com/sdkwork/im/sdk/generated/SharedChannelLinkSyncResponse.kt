package com.sdkwork.im.sdk.generated

data class SharedChannelLinkSyncResponse(
    val tenantId: String,
    val conversationId: String,
    val memberId: String,
    val principalId: String,
    val principalKind: String,
    val role: String,
    val state: String,
    val joinedAt: String,
    val invitedBy: String? = null,
    val removedAt: String? = null,
    val attributes: Map<String, String>? = null,
    val proofVersion: String,
    val requestKey: String,
    val status: String
)
