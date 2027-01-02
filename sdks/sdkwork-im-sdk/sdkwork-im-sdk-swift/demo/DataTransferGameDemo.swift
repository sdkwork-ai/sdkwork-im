import Foundation
import ImSDK
import SDKworkCommon

let gameKeyMetadataKey = "sdkwork.game.key"
let scenarioMetadataKey = "sdkwork.data.scenario"
let schemaMetadataKey = "sdkwork.data.schema"
let schemaVersionMetadataKey = "sdkwork.data.schemaVersion"

enum DemoError: Error, CustomStringConvertible {
    case invalid(String)
    case response(String)

    var description: String {
        switch self {
        case .invalid(let message), .response(let message):
            return message
        }
    }
}

struct ScenarioDefaults {
    let mode: String
    let deliveryClass: String
    let allowedProtocols: [String]
}

func scenarioDefaults(_ scenario: String) throws -> ScenarioDefaults {
    switch scenario {
    case "realtime-state":
        return ScenarioDefaults(
            mode: "group",
            deliveryClass: "realtime",
            allowedProtocols: ["udp", "tcp", "quic", "websocket"]
        )
    case "reliable-event":
        return ScenarioDefaults(
            mode: "group",
            deliveryClass: "standard",
            allowedProtocols: ["tcp", "quic", "websocket", "http"]
        )
    case "bulk-snapshot":
        return ScenarioDefaults(
            mode: "group",
            deliveryClass: "bulk",
            allowedProtocols: ["tcp", "quic", "websocket", "http"]
        )
    case "broadcast-announcement":
        return ScenarioDefaults(
            mode: "broadcast",
            deliveryClass: "standard",
            allowedProtocols: ["tcp", "websocket"]
        )
    default:
        throw DemoError.invalid("unsupported data transfer scenario: \(scenario)")
    }
}

func validateToken(_ field: String, _ value: String, _ maxBytes: Int) throws -> String {
    let normalized = value.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !normalized.isEmpty,
          normalized.utf8.count <= maxBytes,
          normalized.range(of: "^[a-z0-9][a-z0-9._-]*$", options: .regularExpression) != nil
    else {
        throw DemoError.invalid(
            "\(field) must match [a-z0-9][a-z0-9._-]* and contain 1 to \(maxBytes) bytes."
        )
    }
    return normalized
}

struct GameDataProfile {
    let gameKey: String
    let scenario: String
    let schema: String
    var schemaVersion = 1
    var name: String?
    var mode: String?
    var directPeerPrincipalId: String?
    var deliveryClass: String?
    var allowedProtocols: [String]?
    var ttlMs: String?
    var maxMembers: Int?
    var maxPayloadBytes: String?
    var maxRetainedMessages: Int?
    var metadata: [String: String] = [:]

    struct Resolved {
        let gameKey: String
        let scenario: String
        let schema: String
        let schemaVersion: Int
        let name: String
        let mode: String
        let directPeerPrincipalId: String?
        let deliveryClass: String
        let allowedProtocols: [String]
        let ttlMs: String?
        let maxMembers: Int?
        let maxPayloadBytes: String?
        let maxRetainedMessages: Int?
        let metadata: [String: String]
    }

    func resolve() throws -> Resolved {
        let resolvedGameKey = try validateToken("gameKey", gameKey, 64)
        let resolvedSchema = try validateToken("schema", schema, 128)
        let defaults = try scenarioDefaults(scenario)
        guard schemaVersion > 0 else {
            throw DemoError.invalid("schemaVersion must be a positive integer.")
        }
        let resolvedMode = mode ?? defaults.mode
        let resolvedDeliveryClass = deliveryClass ?? defaults.deliveryClass
        if scenario == "broadcast-announcement" && resolvedMode != "broadcast" {
            throw DemoError.invalid("scenario broadcast-announcement requires mode \"broadcast\".")
        }
        if resolvedMode == "direct" {
            guard let peer = directPeerPrincipalId?.trimmingCharacters(in: .whitespacesAndNewlines),
                  !peer.isEmpty else {
                throw DemoError.invalid("directPeerPrincipalId is required for direct channels.")
            }
        }
        let expectedTier: String
        switch scenario {
        case "realtime-state": expectedTier = "realtime"
        case "reliable-event": expectedTier = "standard"
        case "bulk-snapshot": expectedTier = "bulk"
        case "broadcast-announcement": expectedTier = "standard"
        default: throw DemoError.invalid("unsupported data transfer scenario: \(scenario)")
        }
        guard resolvedDeliveryClass == expectedTier else {
            throw DemoError.invalid(
                "scenario \(scenario) requires deliveryClass \"\(expectedTier)\"."
            )
        }
        for reserved in [gameKeyMetadataKey, scenarioMetadataKey, schemaMetadataKey, schemaVersionMetadataKey] {
            if metadata[reserved] != nil {
                throw DemoError.invalid("metadata key \(reserved) is managed by the game profile helper.")
            }
        }
        var resolvedMetadata = metadata
        resolvedMetadata[gameKeyMetadataKey] = resolvedGameKey
        resolvedMetadata[scenarioMetadataKey] = scenario
        resolvedMetadata[schemaMetadataKey] = resolvedSchema
        resolvedMetadata[schemaVersionMetadataKey] = String(schemaVersion)
        let protocols = allowedProtocols.flatMap { $0.isEmpty ? nil : $0 } ?? defaults.allowedProtocols
        let resolvedName = (name?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty == false)
            ? name!.trimmingCharacters(in: .whitespacesAndNewlines)
            : "\(resolvedGameKey)-\(scenario)"
        return Resolved(
            gameKey: resolvedGameKey,
            scenario: scenario,
            schema: resolvedSchema,
            schemaVersion: schemaVersion,
            name: resolvedName,
            mode: resolvedMode,
            directPeerPrincipalId: resolvedMode == "direct"
                ? directPeerPrincipalId?.trimmingCharacters(in: .whitespacesAndNewlines)
                : nil,
            deliveryClass: resolvedDeliveryClass,
            allowedProtocols: protocols,
            ttlMs: ttlMs,
            maxMembers: maxMembers,
            maxPayloadBytes: maxPayloadBytes,
            maxRetainedMessages: maxRetainedMessages,
            metadata: resolvedMetadata
        )
    }

    func createRequest() throws -> CreateDataChannelRequest {
        let resolved = try resolve()
        return CreateDataChannelRequest(
            name: resolved.name,
            mode: resolved.mode,
            deliveryClass: resolved.deliveryClass,
            allowedProtocols: resolved.allowedProtocols,
            directPeerPrincipalId: resolved.directPeerPrincipalId,
            maxMembers: resolved.maxMembers,
            maxPayloadBytes: resolved.maxPayloadBytes,
            ttlMs: resolved.ttlMs,
            maxRetainedMessages: resolved.maxRetainedMessages,
            metadata: resolved.metadata
        )
    }

    func envelope(payload: Any) throws -> [String: Any] {
        let resolved = try resolve()
        return [
            "schema": resolved.schema,
            "schemaVersion": resolved.schemaVersion,
            "gameKey": resolved.gameKey,
            "sentAtMs": String(Int(Date().timeIntervalSince1970 * 1000)),
            "payload": payload,
        ]
    }
}

func asMap(_ value: Any?) throws -> [String: Any] {
    guard let map = value as? [String: Any] else {
        throw DemoError.response("expected JSON object response but got: \(String(describing: value))")
    }
    return map
}

func responseItem(_ data: Any?) throws -> [String: Any] {
    let root = try asMap(data)
    return (root["item"] as? [String: Any]) ?? root
}

func parseEnvelope(_ data: Data) throws -> [String: Any] {
    guard let envelope = try JSONSerialization.jsonObject(with: data) as? [String: Any] else {
        throw DemoError.invalid("game data envelope must be a JSON object.")
    }
    _ = try validateToken("gameKey", envelope["gameKey"] as? String ?? "", 64)
    _ = try validateToken("schema", envelope["schema"] as? String ?? "", 128)
    guard let version = envelope["schemaVersion"] as? Int, version > 0 else {
        throw DemoError.invalid("schemaVersion must be a positive integer.")
    }
    guard let sentAt = envelope["sentAtMs"] as? String,
          sentAt.range(of: "^[0-9]+$", options: .regularExpression) != nil else {
        throw DemoError.invalid("sentAtMs must be a non-negative decimal int64 string.")
    }
    guard envelope["payload"] != nil else {
        throw DemoError.invalid("game data envelope requires payload.")
    }
    return envelope
}

func environment(_ name: String, _ fallback: String? = nil) throws -> String {
    let raw = ProcessInfo.processInfo.environment[name]?.trimmingCharacters(in: .whitespacesAndNewlines)
    let value = (raw?.isEmpty == false ? raw! : fallback)?.trimmingCharacters(in: .whitespacesAndNewlines)
    guard let resolved = value, !resolved.isEmpty else {
        throw DemoError.invalid("\(name) is required.")
    }
    return resolved
}

func demoGameKey() throws -> String {
    let raw = try environment("IM_GAME_KEY", "sdkwork-demo").lowercased()
    var normalized = raw.replacingOccurrences(of: "[^a-z0-9._-]+", with: "-", options: .regularExpression)
    normalized = normalized.replacingOccurrences(of: "^[^a-z0-9]+", with: "", options: .regularExpression)
    if normalized.isEmpty {
        return "sdkwork-demo"
    }
    return String(normalized.prefix(64))
}

func runScenario(
    client: SdkworkImClient,
    profile: GameDataProfile,
    payload: Any,
    peerId: String,
    protocolName: String
) async throws {
    let resolved = try profile.resolve()
    print("\nScenario \(resolved.scenario) (\(resolved.schema))")
    let created = try await client.data.channelsCreate(body: profile.createRequest())
    let createdItem = try responseItem(created?.data)
    guard let channelId = createdItem["channelId"] as? String, !channelId.isEmpty else {
        throw DemoError.response("create channel response did not include channelId.")
    }
    do {
        let role: String?
        if resolved.scenario == "broadcast-announcement" {
            role = "subscriber"
        } else if resolved.mode != "direct" {
            role = "member"
        } else {
            role = nil
        }
        if let role = role {
            _ = try await client.data.channelsMembersCreate(
                channelId: channelId,
                body: AddDataMemberRequest(principalId: peerId, role: role)
            )
        }
        let envelope = try profile.envelope(payload: payload)
        let envelopeData = try JSONSerialization.data(withJSONObject: envelope)
        let published = try await client.data.channelsMessagesCreate(
            channelId: channelId,
            body: PublishDataMessageRequest(
                clientMessageId: "\(resolved.scenario)-\(Int(Date().timeIntervalSince1970 * 1000))",
                deliveryClass: resolved.deliveryClass,
                protocol_: protocolName,
                contentType: "application/json",
                payload: envelopeData.base64EncodedString()
            )
        )
        let item = try responseItem(published?.data)
        let message = try asMap(item["message"])
        print(
            "  published seq=\(message["seq"] ?? "") bytes=\(message["payloadBytes"] ?? "") " +
            "contentType=\(message["contentType"] ?? "")"
        )

        let page = try await client.data.channelsMessagesList(channelId: channelId, pageSize: 20)
        let pageData = try asMap(page?.data)
        guard let items = pageData["items"] as? [[String: Any]], !items.isEmpty else {
            throw DemoError.response("channel \(channelId) has no retained messages to verify.")
        }
        var lastSeq = "0"
        for entry in items {
            guard let encoded = entry["payload"] as? String,
                  let decoded = Data(base64Encoded: encoded) else {
                throw DemoError.response("retained message payload is not valid base64.")
            }
            let envelope = try parseEnvelope(decoded)
            print(
                "  pulled seq=\(entry["seq"] ?? "") schema=\(envelope["schema"] ?? "") " +
                "v\(envelope["schemaVersion"] ?? "") game=\(envelope["gameKey"] ?? "")"
            )
            lastSeq = String(describing: entry["seq"] ?? "0")
        }
        _ = try await client.data.channelsAck(
            channelId: channelId,
            body: AckDataMessagesRequest(ackedSeq: lastSeq)
        )
    } catch {
        try? await client.data.channelsDelete(channelId: channelId)
        throw error
    }
    do {
        try await client.data.channelsDelete(channelId: channelId)
    } catch {
        fputs("  cleanup failed for \(channelId): \(error)\n", stderr)
    }
}

@main
struct DataTransferGameDemoMain {
    static func main() async {
        do {
            let baseURL = try environment("IM_BASE_URL", "http://127.0.0.1:28080")
            let authToken = try environment("IM_AUTH_TOKEN")
            let accessToken = try environment("IM_ACCESS_TOKEN")
            let peerId = try environment("IM_DEMO_PEER_ID", "2")
            let gameKey = try demoGameKey()
            let suffix = String(Int(Date().timeIntervalSince1970 * 1000), radix: 36)
            let client = SdkworkImClient(baseURL: baseURL)
            client.setAuthToken(authToken).setAccessToken(accessToken)
            print("IM data transfer game demo base=\(baseURL) game=\(gameKey)")

            try await runScenario(
                client: client,
                profile: GameDataProfile(
                    gameKey: gameKey,
                    scenario: "realtime-state",
                    schema: "game.demo.direct-state.v1",
                    name: "\(gameKey)-direct-\(suffix)",
                    mode: "direct",
                    directPeerPrincipalId: peerId,
                    allowedProtocols: ["udp", "tcp"],
                    ttlMs: "15000"
                ),
                payload: ["x": 10, "y": 20, "tick": 1],
                peerId: peerId,
                protocolName: "udp"
            )

            try await runScenario(
                client: client,
                profile: GameDataProfile(
                    gameKey: gameKey,
                    scenario: "reliable-event",
                    schema: "game.demo.match-event.v1",
                    name: "\(gameKey)-group-\(suffix)",
                    mode: "group",
                    allowedProtocols: ["tcp", "websocket", "http"],
                    maxMembers: 8,
                    maxRetainedMessages: 128,
                    metadata: ["demo.owner": "swift-sdk"]
                ),
                payload: ["action": "move", "from": "e2", "to": "e4", "seq": 1],
                peerId: peerId,
                protocolName: "tcp"
            )

            let entities = (0..<256).map { index in
                ["id": "e-\(index)", "x": index % 32, "y": index / 32] as [String: Any]
            }
            try await runScenario(
                client: client,
                profile: GameDataProfile(
                    gameKey: gameKey,
                    scenario: "bulk-snapshot",
                    schema: "game.demo.replay-snapshot.v1",
                    name: "\(gameKey)-bulk-\(suffix)",
                    mode: "group",
                    allowedProtocols: ["tcp", "websocket", "http"],
                    maxPayloadBytes: "1048576",
                    maxRetainedMessages: 16,
                    metadata: ["demo.compression": "none"]
                ),
                payload: ["room": "demo-room", "tick": 120, "entities": entities],
                peerId: peerId,
                protocolName: "tcp"
            )

            try await runScenario(
                client: client,
                profile: GameDataProfile(
                    gameKey: gameKey,
                    scenario: "broadcast-announcement",
                    schema: "game.demo.arena-notice.v1",
                    name: "\(gameKey)-arena-\(suffix)",
                    mode: "broadcast",
                    allowedProtocols: ["tcp", "websocket"],
                    maxMembers: 1024,
                    metadata: ["demo.channel": "arena"]
                ),
                payload: ["event": "season-start", "season": 3],
                peerId: peerId,
                protocolName: "websocket"
            )

            print("\nIM data transfer game demo completed.")
        } catch {
            fputs("IM data transfer game demo failed: \(error)\n", stderr)
            exit(1)
        }
    }
}
