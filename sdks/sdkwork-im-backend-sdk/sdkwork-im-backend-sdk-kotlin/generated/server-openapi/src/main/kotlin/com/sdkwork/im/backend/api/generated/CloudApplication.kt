package com.sdkwork.im.backend.api.generated

data class CloudApplication(
    val applicationId: String,
    val appKey: String,
    val name: String,
    val description: String,
    val iconUrl: String? = null,
    val appType: String,
    val status: String,
    val environments: List<CloudEnvironment>,
    val createdBy: String,
    val createdAt: String,
    val updatedAt: String,
    val disabledAt: String? = null
)
