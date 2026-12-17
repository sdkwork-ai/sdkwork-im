package com.sdkwork.im.backend.api.generated

data class CloudEnvironment(
    val environment: String,
    val status: String,
    val settings: Map<String, Any>,
    val createdAt: String,
    val updatedAt: String
)
