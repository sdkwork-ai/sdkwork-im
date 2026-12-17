package com.sdkwork.im.sdk.generated

data class CloudDevice(
    val deviceId: String,
    val userId: String,
    val deviceName: String,
    val deviceType: String,
    val osVersion: String,
    val clientVersion: String,
    val status: String,
    val createdAt: String,
    val lastActiveAt: String,
    val revokedAt: String? = null
)
