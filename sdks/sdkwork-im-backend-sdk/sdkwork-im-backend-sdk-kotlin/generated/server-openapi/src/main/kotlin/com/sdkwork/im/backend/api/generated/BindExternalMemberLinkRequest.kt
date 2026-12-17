package com.sdkwork.im.backend.api.generated

data class BindExternalMemberLinkRequest(
    val connectionId: String,
    val eventId: String,
    val externalDisplayName: String? = null,
    val externalMemberId: String,
    val linkId: String,
    val linkedAt: String,
    val localActorId: String,
    val localActorKind: String
)
