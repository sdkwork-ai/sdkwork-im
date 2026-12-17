package com.sdkwork.im.backend.api.generated

data class AuditRecordAnchorRequest(
    val recordId: String,
    val aggregateType: String,
    val aggregateId: String,
    val action: String,
    val payload: String? = null
)
