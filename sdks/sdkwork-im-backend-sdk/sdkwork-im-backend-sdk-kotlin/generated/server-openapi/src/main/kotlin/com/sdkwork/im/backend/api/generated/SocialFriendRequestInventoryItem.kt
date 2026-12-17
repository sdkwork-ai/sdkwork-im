package com.sdkwork.im.backend.api.generated

data class SocialFriendRequestInventoryItem(
    val tenantId: String,
    val friendRequestId: String,
    val requesterUserId: String,
    val targetUserId: String,
    val status: String,
    val requestMessage: String? = null,
    val expiredAt: String? = null,
    val createdAt: String,
    val updatedAt: String,
    val requesterDisplayName: String? = null,
    val requesterAvatarUrl: String? = null
)
