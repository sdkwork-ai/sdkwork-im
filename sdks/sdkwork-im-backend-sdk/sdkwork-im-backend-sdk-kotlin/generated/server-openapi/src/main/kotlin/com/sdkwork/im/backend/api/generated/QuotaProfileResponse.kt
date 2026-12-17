package com.sdkwork.im.backend.api.generated

data class QuotaProfileResponse(
    val maxConcurrentSessionsPerTenant: String,
    val maxInflightMessages: String,
    val maxPayloadBytes: String,
    val maxSubscriptionsPerSession: String,
    val profileId: String
)
