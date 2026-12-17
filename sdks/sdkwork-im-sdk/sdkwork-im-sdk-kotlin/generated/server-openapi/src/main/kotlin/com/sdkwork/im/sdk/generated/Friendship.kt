package com.sdkwork.im.sdk.generated

data class Friendship(
    val tenantId: String,
    val friendshipId: String,
    val initiatorUserId: String,
    val userLowId: String,
    val userHighId: String,
    val status: String,
    val establishedAt: String? = null,
    val updatedAt: String
)
