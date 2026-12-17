package com.sdkwork.im.backend.api.generated

data class AuditChainVerification(
    val tenantId: String,
    val verifiedAt: String,
    val total: String,
    val chainHeadHash: String,
    val chainValid: Boolean
)
