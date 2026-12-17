package com.sdkwork.im.backend.api.generated

data class ClientCompatibilityResponse(
    val blockedExperimentalCapabilities: List<String>,
    val clientType: String,
    val minimumProtocolVersion: String,
    val supportedBindings: List<String>,
    val supportedCapabilities: List<String>,
    val supportedCodecs: List<String>
)
