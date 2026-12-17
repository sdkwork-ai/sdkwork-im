package com.sdkwork.im.backend.api.generated

data class ActivateFriendshipRequest(
    val directChatId: String? = null,
    val establishedAt: String,
    val eventId: String,
    val friendshipId: String,
    val initiatorUserId: String,
    val peerUserId: String
)
