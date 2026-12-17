package com.sdkwork.im.sdk.generated

data class CommitEnvelopeResponse(
    val eventId: String,
    val tenantId: String,
    val eventType: String,
    val eventVersion: Int,
    val aggregateType: String,
    val aggregateId: String,
    val scopeType: String,
    val scopeId: String,
    val orderingKey: String,
    val orderingSeq: String,
    val causationId: String? = null,
    val correlationId: String? = null,
    val idempotencyKey: String? = null,
    val actor: EventActor,
    val occurredAt: String,
    val committedAt: String,
    val payloadSchema: String? = null,
    val payload: String,
    val retentionClass: String,
    val auditClass: String
)
