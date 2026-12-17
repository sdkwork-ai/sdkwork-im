package com.sdkwork.im.sdk.generated

data class BlockUserRequest(
    val blockedUserId: String,
    val scope: String,
    val directChatId: String? = null,
    val expiresAt: String? = null
)
