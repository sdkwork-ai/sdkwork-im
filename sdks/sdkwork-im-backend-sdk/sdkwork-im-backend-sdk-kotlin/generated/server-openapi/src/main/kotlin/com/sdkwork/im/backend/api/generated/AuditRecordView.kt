package com.sdkwork.im.backend.api.generated

data class AuditRecordView(
    val tenantId: String,
    val recordId: String,
    val auditSeq: String,
    val aggregateType: String,
    val aggregateId: String,
    val action: String,
    val actorId: String,
    val actorKind: String,
    val actorSessionId: String? = null,
    val payload: String? = null,
    val recordedAt: String,
    val chainPrevHash: String? = null,
    val chainHash: String
)
