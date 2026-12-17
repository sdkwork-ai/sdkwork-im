package com.sdkwork.im.sdk.generated

data class ContactRecommendationView(
    val tenantId: String,
    val ownerUserId: String,
    val targetUserId: String,
    val recommendationId: String,
    val targetConversationId: String? = null,
    val createdAt: String
)
