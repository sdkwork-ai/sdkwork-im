package com.sdkwork.im.backend.api.generated

data class ProviderBindingDriftItem(
    val tenantId: String,
    val domain: String,
    val baselineSelectedPluginId: String,
    val selectedPluginId: String,
    val baselineSelectionSource: String,
    val selectionSource: String,
    val driftKind: String
)
