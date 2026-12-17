package com.sdkwork.im.backend.api.generated

data class BlockUserRequest(
    val blockId: String,
    val blockedUserId: String,
    val blockerUserId: String,
    val directChatId: String? = null,
    val effectiveAt: String,
    val eventId: String,
    val expiresAt: String? = null,
    val scope: String
)
