package com.sdkwork.im.sdk.generated

data class RtcSignalEvent(
    val tenantId: String,
    val rtcSessionId: String,
    val signalSeq: String,
    val conversationId: String? = null,
    val rtcMode: String,
    val signalType: String,
    val schemaRef: String? = null,
    val payload: String,
    val sender: RtcSignalSender,
    val signalingStreamId: String? = null,
    val occurredAt: String
)
