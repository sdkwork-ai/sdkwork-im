package com.sdkwork.im.sdk.generated

data class RtcSessionMutationResponse(
    val tenantId: String,
    val rtcSessionId: String,
    val conversationId: String? = null,
    val initiatorId: String,
    val initiatorKind: String,
    val providerPluginId: String? = null,
    val providerSessionId: String? = null,
    val accessEndpoint: String? = null,
    val providerRegion: String? = null,
    val rtcMode: String,
    val state: String,
    val signalingStreamId: String? = null,
    val artifactMessageId: String? = null,
    val startedAt: String,
    val endedAt: String? = null,
    val requestKey: String,
    val deliveryStatus: String,
    val proofVersion: String
)
