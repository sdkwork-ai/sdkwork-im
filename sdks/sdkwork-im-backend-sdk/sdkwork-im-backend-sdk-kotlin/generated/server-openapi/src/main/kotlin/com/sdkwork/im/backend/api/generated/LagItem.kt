package com.sdkwork.im.backend.api.generated

data class LagItem(
    val component: String,
    val scopeId: String,
    val currentOffset: String,
    val committedOffset: String,
    val lag: String
)
