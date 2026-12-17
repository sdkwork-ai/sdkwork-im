package com.sdkwork.im.backend.api.generated

data class ProtocolRegistryResponse(
    val bindings: List<String>,
    val codecs: List<String>,
    val compatibilityMatrix: List<ClientCompatibilityResponse>,
    val protocolVersion: String,
    val schemas: List<ProtocolSchemaResponse>
)
