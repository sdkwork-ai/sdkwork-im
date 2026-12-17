package com.sdkwork.im.backend.api.generated

data class ProviderBindingSnapshot(
    val status: String,
    val interfaceVersion: String,
    val tenantId: String,
    val effectiveBindings: List<ProviderBindingItem>,
    val precedence: List<String>
)
