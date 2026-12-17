package com.sdkwork.im.sdk.generated

data class SpaceInviteView(
    val invitationId: String,
    val inviterUserId: String,
    val inviteeUserId: String? = null,
    val targetType: String,
    val targetId: String,
    val role: String,
    val status: String,
    val createdAt: String
)
