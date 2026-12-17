package com.sdkwork.im.sdk.generated

data class RtcSignalSender(
    val id: String,
    val kind: String,
    val memberId: String? = null,
    val deviceId: String? = null,
    val sessionId: String? = null,
    val metadata: Map<String, Any>
)
