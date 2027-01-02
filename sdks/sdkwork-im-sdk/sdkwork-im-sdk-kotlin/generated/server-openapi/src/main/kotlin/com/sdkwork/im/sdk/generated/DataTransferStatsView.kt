package com.sdkwork.im.sdk.generated

data class DataTransferStatsView(
    val channelCount: String,
    val activeLinkCount: String,
    val totalChannelsCreated: String,
    val totalChannelsDeleted: String,
    val totalMessagesPublished: String,
    val totalMessageBytes: String,
    val totalDeliveries: String,
    val totalRealtimeDropped: String,
    val totalBackpressureDropped: String,
    val totalRateLimited: String,
    val totalDuplicates: String,
    val totalTrimmedMessages: String,
    val pendingMessages: String
)
