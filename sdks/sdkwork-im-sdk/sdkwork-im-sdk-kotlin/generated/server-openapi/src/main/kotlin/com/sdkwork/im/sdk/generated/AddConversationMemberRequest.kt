package com.sdkwork.im.sdk.generated

data class AddConversationMemberRequest(
    val principalId: String,
    val principalKind: String,
    val role: String,
    val attributes: Map<String, Any>? = null
)
