package com.sdkwork.im.backend.api.generated

data class RolloutPolicyResponse(
    val cellSelector: String,
    val operatorOverride: Boolean,
    val policyId: String,
    val regionSelector: String,
    val releaseChannel: String,
    val tenantAllowlist: List<String>,
    val trafficPercent: String
)
