package com.sdkwork.im.backend.api.generated

data class RouteMigrationResult(
    val migratedRouteCount: String,
    val sourceDrainStatus: String,
    val sourceNodeId: String,
    val sourceRebalanceState: String,
    val targetDrainStatus: String,
    val targetNodeId: String,
    val targetRebalanceState: String
)
