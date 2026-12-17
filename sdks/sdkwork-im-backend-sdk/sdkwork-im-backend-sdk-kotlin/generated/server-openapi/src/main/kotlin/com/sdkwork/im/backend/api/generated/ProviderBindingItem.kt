package com.sdkwork.im.backend.api.generated

data class ProviderBindingItem(
    val domain: String,
    val defaultPluginId: String,
    val selectedPluginId: String,
    val selectionSource: String,
    val tenantOverrideAllowed: Boolean
)
