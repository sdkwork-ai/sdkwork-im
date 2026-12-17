package com.sdkwork.im.backend.api.generated

data class SdkCompatibilityBaselineResponse(
    val appSdkFamily: String,
    val backendSdkFamily: String,
    val imSdkFamily: String,
    val rtcSdkFamily: String,
    val matrixClientTypes: List<String>,
    val protocolGovernancePath: String,
    val protocolRegistryPath: String
)
