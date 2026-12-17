package com.sdkwork.im.backend.api.generated

data class EffectiveProtocolSnapshotResponse(
    val allowedBindings: List<String>,
    val allowedCodecs: List<String>,
    val enabledCapabilities: List<String>,
    val killSwitchActive: Boolean,
    val precedence: List<String>,
    val protocolVersion: String,
    val quotaProfileId: String,
    val releaseChannel: String
)
