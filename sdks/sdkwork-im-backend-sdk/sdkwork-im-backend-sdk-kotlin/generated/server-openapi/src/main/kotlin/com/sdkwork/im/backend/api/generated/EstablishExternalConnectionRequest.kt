package com.sdkwork.im.backend.api.generated

data class EstablishExternalConnectionRequest(
    val connectionId: String,
    val connectionKind: String,
    val establishedAt: String,
    val eventId: String,
    val externalOrgName: String? = null,
    val externalTenantId: String
)
