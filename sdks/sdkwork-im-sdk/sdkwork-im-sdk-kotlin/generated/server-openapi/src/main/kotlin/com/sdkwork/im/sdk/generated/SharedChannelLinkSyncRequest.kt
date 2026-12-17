package com.sdkwork.im.sdk.generated

data class SharedChannelLinkSyncRequest(
    val conversationId: String,
    val sharedChannelPolicyId: String,
    val externalConnectionId: String,
    val localActorId: String,
    val localActorKind: String,
    val externalMemberId: String,
    val requestKey: String? = null
)
