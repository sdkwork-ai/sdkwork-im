package com.sdkwork.im.backend.api.generated

data class CloudCredentialRotation(
    val accepted: Boolean,
    val resourceId: String? = null,
    val status: String? = null,
    val credential: CloudCredential,
    val secret: String
)
