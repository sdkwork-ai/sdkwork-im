package com.sdkwork.im.sdk.generated

data class CloudCreateGameRoomRequest(
    val gameId: String,
    val name: String,
    val ownerUserId: String,
    val memberUserIds: List<String>? = null,
    val maxMembers: String? = null,
    val metadata: Map<String, Any>? = null
)
