package com.sdkwork.im.backend.api.generated

data class ProtocolSchemaResponse(
    val bindingProtocols: List<String>,
    val kind: String,
    val requiredCapabilities: List<String>,
    val schema: String,
    val stage: String,
    val supportedConsumers: List<String>
)
