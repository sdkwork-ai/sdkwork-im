package com.sdkwork.im.backend.api.generated

data class SubmitFriendRequestRequest(
    val eventId: String,
    val requestMessage: String? = null,
    val requestedAt: String,
    val requesterUserId: String,
    val targetUserId: String
)
