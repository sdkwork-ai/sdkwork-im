package com.sdkwork.im.sdk.generated

data class ConversationProfileView(
    val tenantId: String,
    val conversationId: String,
    val displayName: String,
    val avatarUrl: String,
    val notice: String,
    val updatedAt: String,
    val updatedByPrincipalKind: String? = null,
    val updatedByPrincipalId: String? = null
)
