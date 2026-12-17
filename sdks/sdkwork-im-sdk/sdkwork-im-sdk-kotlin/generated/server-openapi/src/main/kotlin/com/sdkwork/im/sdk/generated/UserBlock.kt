package com.sdkwork.im.sdk.generated

data class UserBlock(
    val tenantId: String,
    val blockId: String,
    val blockerUserId: String,
    val blockedUserId: String,
    val scope: String,
    val status: String,
    val directChatId: String? = null,
    val expiresAt: String? = null,
    val createdAt: String,
    val updatedAt: String
)
