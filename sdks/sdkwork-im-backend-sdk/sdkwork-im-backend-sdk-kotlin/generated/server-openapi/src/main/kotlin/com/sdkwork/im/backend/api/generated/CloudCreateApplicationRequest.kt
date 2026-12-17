package com.sdkwork.im.backend.api.generated

data class CloudCreateApplicationRequest(
    val appKey: String,
    val name: String,
    val description: String? = null,
    val iconUrl: String? = null,
    val appType: String? = null,
    val settings: Map<String, Any>? = null
)
