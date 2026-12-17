package com.sdkwork.im.backend.api.generated

data class KillSwitchResponse(
    val active: Boolean,
    val disabledBindings: List<String>,
    val disabledCapabilities: List<String>,
    val disabledCodecs: List<String>,
    val reason: String,
    val ruleId: String
)
