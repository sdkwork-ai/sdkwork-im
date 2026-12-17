package com.sdkwork.im.backend.api.generated

data class CapabilityProfileResponse(
    val enabledCapabilities: List<String>,
    val experimentalCapabilities: List<String>,
    val profileId: String,
    val releaseChannel: String
)
