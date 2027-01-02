package com.sdkwork.im.sdk.demo

import com.fasterxml.jackson.databind.ObjectMapper
import com.sdkwork.common.core.SdkConfig
import com.sdkwork.im.sdk.generated.*
import java.util.Base64
import kotlinx.coroutines.runBlocking

private const val GAME_KEY_METADATA_KEY = "sdkwork.game.key"
private const val SCENARIO_METADATA_KEY = "sdkwork.data.scenario"
private const val SCHEMA_METADATA_KEY = "sdkwork.data.schema"
private const val SCHEMA_VERSION_METADATA_KEY = "sdkwork.data.schemaVersion"
private val PROFILE_TOKEN = Regex("^[a-z0-9][a-z0-9._-]*$")
private val MAPPER = ObjectMapper()

private data class ScenarioDefaults(
    val mode: String,
    val deliveryClass: String,
    val allowedProtocols: List<String>,
)

private fun scenarioDefaults(scenario: String): ScenarioDefaults = when (scenario) {
    "realtime-state" -> ScenarioDefaults(
        "group", "realtime", listOf("udp", "tcp", "quic", "websocket"),
    )
    "reliable-event" -> ScenarioDefaults(
        "group", "standard", listOf("tcp", "quic", "websocket", "http"),
    )
    "bulk-snapshot" -> ScenarioDefaults(
        "group", "bulk", listOf("tcp", "quic", "websocket", "http"),
    )
    "broadcast-announcement" -> ScenarioDefaults(
        "broadcast", "standard", listOf("tcp", "websocket"),
    )
    else -> throw IllegalArgumentException("unsupported data transfer scenario: $scenario")
}

private fun validateToken(field: String, value: String, maxBytes: Int): String {
    val normalized = value.trim()
    require(normalized.isNotEmpty() && normalized.toByteArray(Charsets.UTF_8).size <= maxBytes) {
        "$field must contain 1 to $maxBytes bytes."
    }
    require(PROFILE_TOKEN.matches(normalized)) {
        "$field must match [a-z0-9][a-z0-9._-]* (lowercase letters, digits, '.', '_' or '-')."
    }
    return normalized
}

private data class ResolvedProfile(
    val gameKey: String,
    val scenario: String,
    val schema: String,
    val schemaVersion: Int,
    val name: String,
    val mode: String,
    val directPeerPrincipalId: String?,
    val deliveryClass: String,
    val allowedProtocols: List<String>,
    val ttlMs: String?,
    val maxMembers: Int?,
    val maxPayloadBytes: String?,
    val maxRetainedMessages: Int?,
    val metadata: Map<String, String>,
)

private data class GameDataProfile(
    val gameKey: String,
    val scenario: String,
    val schema: String,
    val schemaVersion: Int = 1,
    val name: String? = null,
    val mode: String? = null,
    val directPeerPrincipalId: String? = null,
    val deliveryClass: String? = null,
    val allowedProtocols: List<String>? = null,
    val ttlMs: String? = null,
    val maxMembers: Int? = null,
    val maxPayloadBytes: String? = null,
    val maxRetainedMessages: Int? = null,
    val metadata: Map<String, String> = emptyMap(),
) {
    fun resolve(): ResolvedProfile {
        val resolvedGameKey = validateToken("gameKey", gameKey, 64)
        val resolvedSchema = validateToken("schema", schema, 128)
        val defaults = scenarioDefaults(scenario)
        require(schemaVersion > 0) { "schemaVersion must be a positive integer." }
        val resolvedMode = mode ?: defaults.mode
        val resolvedDeliveryClass = deliveryClass ?: defaults.deliveryClass
        require(scenario != "broadcast-announcement" || resolvedMode == "broadcast") {
            "scenario broadcast-announcement requires mode \"broadcast\"."
        }
        if (resolvedMode == "direct") {
            require(!directPeerPrincipalId.isNullOrBlank()) {
                "directPeerPrincipalId is required for direct channels."
            }
        }
        val expectedTier = when (scenario) {
            "realtime-state" -> "realtime"
            "reliable-event" -> "standard"
            "bulk-snapshot" -> "bulk"
            "broadcast-announcement" -> "standard"
            else -> error("unsupported data transfer scenario: $scenario")
        }
        require(resolvedDeliveryClass == expectedTier) {
            "scenario $scenario requires deliveryClass \"$expectedTier\"."
        }
        for (reserved in listOf(
            GAME_KEY_METADATA_KEY,
            SCENARIO_METADATA_KEY,
            SCHEMA_METADATA_KEY,
            SCHEMA_VERSION_METADATA_KEY,
        )) {
            require(!metadata.containsKey(reserved)) {
                "metadata key $reserved is managed by the game profile helper."
            }
        }
        val protocols = allowedProtocols?.takeIf { it.isNotEmpty() } ?: defaults.allowedProtocols
        val resolvedMetadata = LinkedHashMap(metadata)
        resolvedMetadata[GAME_KEY_METADATA_KEY] = resolvedGameKey
        resolvedMetadata[SCENARIO_METADATA_KEY] = scenario
        resolvedMetadata[SCHEMA_METADATA_KEY] = resolvedSchema
        resolvedMetadata[SCHEMA_VERSION_METADATA_KEY] = schemaVersion.toString()
        return ResolvedProfile(
            gameKey = resolvedGameKey,
            scenario = scenario,
            schema = resolvedSchema,
            schemaVersion = schemaVersion,
            name = name?.trim()?.takeIf { it.isNotEmpty() } ?: "$resolvedGameKey-$scenario",
            mode = resolvedMode,
            directPeerPrincipalId = if (resolvedMode == "direct") directPeerPrincipalId?.trim() else null,
            deliveryClass = resolvedDeliveryClass,
            allowedProtocols = protocols,
            ttlMs = ttlMs,
            maxMembers = maxMembers,
            maxPayloadBytes = maxPayloadBytes,
            maxRetainedMessages = maxRetainedMessages,
            metadata = resolvedMetadata,
        )
    }

    fun createRequest(): CreateDataChannelRequest {
        val resolved = resolve()
        return CreateDataChannelRequest(
            name = resolved.name,
            mode = resolved.mode,
            deliveryClass = resolved.deliveryClass,
            allowedProtocols = resolved.allowedProtocols,
            directPeerPrincipalId = resolved.directPeerPrincipalId,
            maxMembers = resolved.maxMembers,
            maxPayloadBytes = resolved.maxPayloadBytes,
            ttlMs = resolved.ttlMs,
            maxRetainedMessages = resolved.maxRetainedMessages,
            metadata = resolved.metadata,
        )
    }

    fun envelope(payload: Any?): Map<String, Any?> {
        val resolved = resolve()
        return linkedMapOf(
            "schema" to resolved.schema,
            "schemaVersion" to resolved.schemaVersion,
            "gameKey" to resolved.gameKey,
            "sentAtMs" to System.currentTimeMillis().toString(),
            "payload" to payload,
        )
    }
}

private fun asMap(value: Any?): Map<String, Any?> =
    (value as? Map<*, *>)?.entries?.associate { it.key.toString() to it.value }
        ?: error("expected JSON object but got: $value")

private fun responseItem(value: Any?): Map<String, Any?> {
    val root = asMap(value)
    return (root["item"] as? Map<*, *>)?.entries?.associate { it.key.toString() to it.value } ?: root
}

private fun parseEnvelope(value: Map<String, Any?>) {
    validateToken("gameKey", value["gameKey"]?.toString() ?: "", 64)
    validateToken("schema", value["schema"]?.toString() ?: "", 128)
    val version = (value["schemaVersion"] as? Number)?.toInt() ?: 0
    require(version > 0) { "schemaVersion must be a positive integer." }
    val sentAt = value["sentAtMs"]?.toString() ?: ""
    require(Regex("^[0-9]+$").matches(sentAt)) {
        "sentAtMs must be a non-negative decimal int64 string."
    }
    require(value.containsKey("payload")) { "game data envelope requires payload." }
}

private fun env(name: String, fallback: String? = null): String {
    val value = (System.getenv(name) ?: fallback)?.trim()
    require(!value.isNullOrEmpty()) { "$name is required." }
    return value
}

private fun gameKey(): String {
    val raw = env("IM_GAME_KEY", "sdkwork-demo").lowercase()
    val normalized = raw.replace(Regex("[^a-z0-9._-]+"), "-")
        .replace(Regex("^[^a-z0-9]+"), "")
    return (normalized.ifEmpty { "sdkwork-demo" }).take(64)
}

private suspend fun runScenario(
    client: SdkworkImClient,
    profile: GameDataProfile,
    payload: Any?,
    peerId: String,
    protocol: String,
) {
    val resolved = profile.resolve()
    println("\nScenario ${resolved.scenario} (${resolved.schema})")
    val created = client.data_.channelsCreate(profile.createRequest())
    val channelId = responseItem(created?.data_)["channelId"] as? String
        ?: error("create channel response did not include channelId.")
    try {
        val role = when {
            resolved.scenario == "broadcast-announcement" -> "subscriber"
            resolved.mode != "direct" -> "member"
            else -> null
        }
        if (role != null) {
            client.data_.channelsMembersCreate(
                channelId,
                AddDataMemberRequest(principalId = peerId, role = role),
            )
        }
        val envelopeJson = MAPPER.writeValueAsString(profile.envelope(payload))
        val published = client.data_.channelsMessagesCreate(
            channelId,
            PublishDataMessageRequest(
                clientMessageId = "${resolved.scenario}-${System.currentTimeMillis()}",
                deliveryClass = resolved.deliveryClass,
                protocol = protocol,
                contentType = "application/json",
                payload = Base64.getEncoder().encodeToString(envelopeJson.toByteArray()),
            ),
        )
        val message = asMap(responseItem(published?.data_)["message"])
        println(
            "  published seq=${message["seq"]} bytes=${message["payloadBytes"]} " +
                "contentType=${message["contentType"]}",
        )

        val page = client.data_.channelsMessagesList(channelId, 20, null)
        val pageData = asMap(page?.data_)
        @Suppress("UNCHECKED_CAST")
        val items = pageData["items"] as? List<Map<String, Any?>> ?: emptyList()
        check(items.isNotEmpty()) { "channel $channelId has no retained messages to verify." }
        var lastSeq = "0"
        for (item in items) {
            val encoded = item["payload"] as? String ?: ""
            val decoded = String(Base64.getDecoder().decode(encoded), Charsets.UTF_8)
            val envelope = MAPPER.readValue(decoded, Map::class.java)
                .entries.associate { it.key.toString() to it.value }
            parseEnvelope(envelope)
            println(
                "  pulled seq=${item["seq"]} schema=${envelope["schema"]} " +
                    "v${envelope["schemaVersion"]} game=${envelope["gameKey"]}",
            )
            lastSeq = item["seq"]?.toString() ?: lastSeq
        }
        client.data_.channelsAck(channelId, AckDataMessagesRequest(ackedSeq = lastSeq))
    } finally {
        try {
            client.data_.channelsDelete(channelId)
        } catch (error: Exception) {
            System.err.println("  cleanup failed for $channelId: $error")
        }
    }
}

fun main() = runBlocking {
    val baseUrl = env("IM_BASE_URL", "http://127.0.0.1:28080")
    val authToken = env("IM_AUTH_TOKEN")
    val accessToken = env("IM_ACCESS_TOKEN")
    val peerId = env("IM_DEMO_PEER_ID", "2")
    val game = gameKey()
    val suffix = java.lang.Long.toString(System.currentTimeMillis(), 36)

    val client = SdkworkImClient(SdkConfig(baseUrl = baseUrl))
    client.setAuthToken(authToken).setAccessToken(accessToken)
    println("IM data transfer game demo base=$baseUrl game=$game")

    runScenario(
        client,
        GameDataProfile(
            gameKey = game,
            scenario = "realtime-state",
            schema = "game.demo.direct-state.v1",
            name = "$game-direct-$suffix",
            mode = "direct",
            directPeerPrincipalId = peerId,
            allowedProtocols = listOf("udp", "tcp"),
            ttlMs = "15000",
        ),
        mapOf("x" to 10, "y" to 20, "tick" to 1),
        peerId,
        "udp",
    )

    runScenario(
        client,
        GameDataProfile(
            gameKey = game,
            scenario = "reliable-event",
            schema = "game.demo.match-event.v1",
            name = "$game-group-$suffix",
            mode = "group",
            allowedProtocols = listOf("tcp", "websocket", "http"),
            maxMembers = 8,
            maxRetainedMessages = 128,
            metadata = mapOf("demo.owner" to "kotlin-sdk"),
        ),
        mapOf("action" to "move", "from" to "e2", "to" to "e4", "seq" to 1),
        peerId,
        "tcp",
    )

    val entities = (0 until 256).map { index ->
        mapOf("id" to "e-$index", "x" to index % 32, "y" to index / 32)
    }
    runScenario(
        client,
        GameDataProfile(
            gameKey = game,
            scenario = "bulk-snapshot",
            schema = "game.demo.replay-snapshot.v1",
            name = "$game-bulk-$suffix",
            mode = "group",
            allowedProtocols = listOf("tcp", "websocket", "http"),
            maxPayloadBytes = "1048576",
            maxRetainedMessages = 16,
            metadata = mapOf("demo.compression" to "none"),
        ),
        mapOf("room" to "demo-room", "tick" to 120, "entities" to entities),
        peerId,
        "tcp",
    )

    runScenario(
        client,
        GameDataProfile(
            gameKey = game,
            scenario = "broadcast-announcement",
            schema = "game.demo.arena-notice.v1",
            name = "$game-arena-$suffix",
            mode = "broadcast",
            allowedProtocols = listOf("tcp", "websocket"),
            maxMembers = 1024,
            metadata = mapOf("demo.channel" to "arena"),
        ),
        mapOf("event" to "season-start", "season" to 3),
        peerId,
        "websocket",
    )

    println("\nIM data transfer game demo completed.")
}
