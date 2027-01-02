package com.sdkwork.im.sdk.demo;

import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.sdkwork.im.sdk.generated.SdkworkImClient;
import com.sdkwork.im.sdk.generated.model.AckDataMessagesRequest;
import com.sdkwork.im.sdk.generated.model.AddDataMemberRequest;
import com.sdkwork.im.sdk.generated.model.CreateDataChannelRequest;
import com.sdkwork.im.sdk.generated.model.DataChannelsMessagesListResponse;
import com.sdkwork.im.sdk.generated.model.DataChannelsMessagesCreateResponse201;
import com.sdkwork.im.sdk.generated.model.DataChannelsCreateResponse201;
import com.sdkwork.im.sdk.generated.model.PublishDataMessageRequest;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Base64;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;

/**
 * Complete game data-transfer demo for the generated Java IM SDK.
 *
 * <p>The game declares a profile (scenario, schema, limits, private metadata);
 * this class maps it onto the generic data channel policy, publishes the
 * uniform cross-language game envelope, pulls and verifies retained messages,
 * acknowledges delivery, and deletes the demo channels.</p>
 */
public final class DataTransferGameDemo {
    private static final String GAME_KEY = "sdkwork.game.key";
    private static final String SCENARIO = "sdkwork.data.scenario";
    private static final String SCHEMA = "sdkwork.data.schema";
    private static final String SCHEMA_VERSION = "sdkwork.data.schemaVersion";
    private static final Pattern PROFILE_TOKEN = Pattern.compile("^[a-z0-9][a-z0-9._-]*$");
    private static final Set<String> RESERVED_KEYS = Set.of(GAME_KEY, SCENARIO, SCHEMA, SCHEMA_VERSION);
    private static final ObjectMapper MAPPER = new ObjectMapper();

    private DataTransferGameDemo() {
    }

    static final class ScenarioDefaults {
        final String mode;
        final String deliveryClass;
        final List<String> allowedProtocols;

        ScenarioDefaults(String mode, String deliveryClass, List<String> allowedProtocols) {
            this.mode = mode;
            this.deliveryClass = deliveryClass;
            this.allowedProtocols = allowedProtocols;
        }
    }

    static final class GameDataProfile {
        final String gameKey;
        final String scenario;
        final String schema;
        int schemaVersion = 1;
        String name;
        String mode;
        String directPeerPrincipalId;
        String deliveryClass;
        List<String> allowedProtocols;
        String ttlMs;
        Integer maxMembers;
        String maxPayloadBytes;
        Integer maxRetainedMessages;
        Map<String, String> metadata = new LinkedHashMap<>();

        GameDataProfile(String gameKey, String scenario, String schema) {
            this.gameKey = gameKey;
            this.scenario = scenario;
            this.schema = schema;
        }

        GameDataProfile schemaVersion(int value) {
            this.schemaVersion = value;
            return this;
        }

        GameDataProfile name(String value) {
            this.name = value;
            return this;
        }

        GameDataProfile mode(String value) {
            this.mode = value;
            return this;
        }

        GameDataProfile directPeerPrincipalId(String value) {
            this.directPeerPrincipalId = value;
            return this;
        }

        GameDataProfile deliveryClass(String value) {
            this.deliveryClass = value;
            return this;
        }

        GameDataProfile allowedProtocols(String... values) {
            this.allowedProtocols = List.of(values);
            return this;
        }

        GameDataProfile ttlMs(String value) {
            this.ttlMs = value;
            return this;
        }

        GameDataProfile maxMembers(int value) {
            this.maxMembers = value;
            return this;
        }

        GameDataProfile maxPayloadBytes(String value) {
            this.maxPayloadBytes = value;
            return this;
        }

        GameDataProfile maxRetainedMessages(int value) {
            this.maxRetainedMessages = value;
            return this;
        }

        GameDataProfile metadata(String key, String value) {
            this.metadata.put(key, value);
            return this;
        }

        ScenarioDefaults defaults() {
            return switch (scenario) {
                case "realtime-state" -> new ScenarioDefaults(
                        "group", "realtime", List.of("udp", "tcp", "quic", "websocket"));
                case "reliable-event" -> new ScenarioDefaults(
                        "group", "standard", List.of("tcp", "quic", "websocket", "http"));
                case "bulk-snapshot" -> new ScenarioDefaults(
                        "group", "bulk", List.of("tcp", "quic", "websocket", "http"));
                case "broadcast-announcement" -> new ScenarioDefaults(
                        "broadcast", "standard", List.of("tcp", "websocket"));
                default -> throw new IllegalArgumentException(
                        "unsupported data transfer scenario: " + scenario);
            };
        }

        Map<String, Object> resolve() {
            String resolvedGameKey = validateToken("gameKey", gameKey, 64);
            String resolvedSchema = validateToken("schema", schema, 128);
            ScenarioDefaults scenarioDefaults = defaults();
            if (schemaVersion <= 0) {
                throw new IllegalArgumentException("schemaVersion must be a positive integer.");
            }
            String resolvedMode = mode != null ? mode : scenarioDefaults.mode;
            String resolvedDeliveryClass =
                    deliveryClass != null ? deliveryClass : scenarioDefaults.deliveryClass;
            if ("broadcast-announcement".equals(scenario) && !"broadcast".equals(resolvedMode)) {
                throw new IllegalArgumentException(
                        "scenario broadcast-announcement requires mode \"broadcast\".");
            }
            if ("direct".equals(resolvedMode)
                    && (directPeerPrincipalId == null || directPeerPrincipalId.isBlank())) {
                throw new IllegalArgumentException(
                        "directPeerPrincipalId is required for direct channels.");
            }
            if ("realtime-state".equals(scenario) && !"realtime".equals(resolvedDeliveryClass)) {
                throw new IllegalArgumentException(
                        "scenario realtime-state requires deliveryClass \"realtime\".");
            }
            if ("reliable-event".equals(scenario) && !"standard".equals(resolvedDeliveryClass)) {
                throw new IllegalArgumentException(
                        "scenario reliable-event requires deliveryClass \"standard\".");
            }
            if ("bulk-snapshot".equals(scenario) && !"bulk".equals(resolvedDeliveryClass)) {
                throw new IllegalArgumentException(
                        "scenario bulk-snapshot requires deliveryClass \"bulk\".");
            }
            if ("broadcast-announcement".equals(scenario)
                    && !"standard".equals(resolvedDeliveryClass)) {
                throw new IllegalArgumentException(
                        "scenario broadcast-announcement requires deliveryClass \"standard\".");
            }
            for (String reserved : RESERVED_KEYS) {
                if (metadata.containsKey(reserved)) {
                    throw new IllegalArgumentException(
                            "metadata key " + reserved + " is managed by the game profile helper.");
                }
            }
            List<String> protocols = allowedProtocols == null
                    ? new ArrayList<>(scenarioDefaults.allowedProtocols)
                    : new ArrayList<>(allowedProtocols);
            if (protocols.isEmpty()) {
                throw new IllegalArgumentException("allowedProtocols must not be empty.");
            }
            Map<String, String> resolvedMetadata = new LinkedHashMap<>(metadata);
            resolvedMetadata.put(GAME_KEY, resolvedGameKey);
            resolvedMetadata.put(SCENARIO, scenario);
            resolvedMetadata.put(SCHEMA, resolvedSchema);
            resolvedMetadata.put(SCHEMA_VERSION, Integer.toString(schemaVersion));

            Map<String, Object> resolved = new LinkedHashMap<>();
            resolved.put("gameKey", resolvedGameKey);
            resolved.put("scenario", scenario);
            resolved.put("schema", resolvedSchema);
            resolved.put("schemaVersion", schemaVersion);
            resolved.put(
                    "name",
                    name != null && !name.isBlank() ? name.trim() : resolvedGameKey + "-" + scenario);
            resolved.put("mode", resolvedMode);
            resolved.put(
                    "directPeerPrincipalId",
                    "direct".equals(resolvedMode) ? directPeerPrincipalId.trim() : null);
            resolved.put("deliveryClass", resolvedDeliveryClass);
            resolved.put("allowedProtocols", protocols);
            resolved.put("ttlMs", ttlMs);
            resolved.put("maxMembers", maxMembers);
            resolved.put("maxPayloadBytes", maxPayloadBytes);
            resolved.put("maxRetainedMessages", maxRetainedMessages);
            resolved.put("metadata", resolvedMetadata);
            return resolved;
        }

        CreateDataChannelRequest toCreateRequest() {
            Map<String, Object> resolved = resolve();
            CreateDataChannelRequest request = new CreateDataChannelRequest();
            request.setName((String) resolved.get("name"));
            request.setMode((String) resolved.get("mode"));
            request.setDeliveryClass((String) resolved.get("deliveryClass"));
            @SuppressWarnings("unchecked")
            List<String> protocols = (List<String>) resolved.get("allowedProtocols");
            request.setAllowedProtocols(protocols);
            request.setDirectPeerPrincipalId((String) resolved.get("directPeerPrincipalId"));
            request.setTtlMs((String) resolved.get("ttlMs"));
            request.setMaxMembers((Integer) resolved.get("maxMembers"));
            request.setMaxPayloadBytes((String) resolved.get("maxPayloadBytes"));
            request.setMaxRetainedMessages((Integer) resolved.get("maxRetainedMessages"));
            @SuppressWarnings("unchecked")
            Map<String, String> resolvedMetadata = (Map<String, String>) resolved.get("metadata");
            request.setMetadata(resolvedMetadata);
            return request;
        }

        Map<String, Object> envelope(Object payload) {
            Map<String, Object> resolved = resolve();
            Map<String, Object> envelope = new LinkedHashMap<>();
            envelope.put("schema", resolved.get("schema"));
            envelope.put("schemaVersion", resolved.get("schemaVersion"));
            envelope.put("gameKey", resolved.get("gameKey"));
            envelope.put("sentAtMs", Long.toString(System.currentTimeMillis()));
            envelope.put("payload", payload);
            return envelope;
        }
    }

    static String validateToken(String field, String value, int maxBytes) {
        String normalized = value == null ? "" : value.trim();
        if (normalized.isEmpty()
                || normalized.getBytes(StandardCharsets.UTF_8).length > maxBytes
                || !PROFILE_TOKEN.matcher(normalized).matches()) {
            throw new IllegalArgumentException(
                    field + " must match [a-z0-9][a-z0-9._-]* and contain 1 to " + maxBytes + " bytes.");
        }
        return normalized;
    }

    @SuppressWarnings("unchecked")
    static Map<String, Object> asMap(Object value) {
        if (value instanceof Map<?, ?> map) {
            return (Map<String, Object>) map;
        }
        throw new IllegalStateException("expected JSON object but got: " + value);
    }

    static Map<String, Object> item(Object responseData) {
        Map<String, Object> data = asMap(responseData);
        Object item = data.get("item");
        return item == null ? data : asMap(item);
    }

    static String channelId(Object responseData) {
        Object id = item(responseData).get("channelId");
        if (id instanceof String value && !value.isEmpty()) {
            return value;
        }
        throw new IllegalStateException("create channel response did not include channelId");
    }

    static Map<String, Object> parseEnvelope(String json) throws Exception {
        Map<String, Object> value = MAPPER.readValue(json, new TypeReference<>() {});
        validateToken("gameKey", String.valueOf(value.get("gameKey")), 64);
        validateToken("schema", String.valueOf(value.get("schema")), 128);
        Object version = value.get("schemaVersion");
        if (!(version instanceof Number number) || number.intValue() <= 0) {
            throw new IllegalArgumentException("schemaVersion must be a positive integer.");
        }
        Object sentAt = value.get("sentAtMs");
        if (!(sentAt instanceof String text) || !text.matches("^[0-9]+$")) {
            throw new IllegalArgumentException("sentAtMs must be a decimal int64 string.");
        }
        if (!value.containsKey("payload")) {
            throw new IllegalArgumentException("game data envelope requires payload.");
        }
        return value;
    }

    static void runScenario(
            SdkworkImClient client,
            GameDataProfile profile,
            Object payload,
            String peerId,
            String protocol) throws Exception {
        Map<String, Object> resolved = profile.resolve();
        System.out.println("\nScenario " + resolved.get("scenario") + " (" + resolved.get("schema") + ")");
        DataChannelsCreateResponse201 created =
                client.getData().channelsCreate(profile.toCreateRequest());
        String channelId = channelId(created.getData());
        try {
            String role = null;
            if ("broadcast-announcement".equals(resolved.get("scenario"))) {
                role = "subscriber";
            } else if (!"direct".equals(resolved.get("mode"))) {
                role = "member";
            }
            if (role != null) {
                AddDataMemberRequest member = new AddDataMemberRequest();
                member.setPrincipalId(peerId);
                member.setRole(role);
                client.getData().channelsMembersCreate(channelId, member);
            }

            PublishDataMessageRequest publish = new PublishDataMessageRequest();
            publish.setClientMessageId(
                    resolved.get("scenario") + "-" + System.currentTimeMillis());
            publish.setDeliveryClass((String) resolved.get("deliveryClass"));
            publish.setProtocol(protocol);
            publish.setContentType("application/json");
            String envelopeJson = MAPPER.writeValueAsString(profile.envelope(payload));
            publish.setPayload(Base64.getEncoder().encodeToString(
                    envelopeJson.getBytes(StandardCharsets.UTF_8)));
            DataChannelsMessagesCreateResponse201 published =
                    client.getData().channelsMessagesCreate(channelId, publish);
            Map<String, Object> item = item(published.getData());
            Map<String, Object> message = asMap(item.get("message"));
            System.out.println(
                    "  published seq=" + message.get("seq")
                            + " bytes=" + message.get("payloadBytes")
                            + " contentType=" + message.get("contentType"));

            DataChannelsMessagesListResponse page =
                    client.getData().channelsMessagesList(channelId, 20, null);
            Map<String, Object> pageData = asMap(page.getData());
            @SuppressWarnings("unchecked")
            List<Map<String, Object>> items = (List<Map<String, Object>>) pageData.get("items");
            if (items == null || items.isEmpty()) {
                throw new IllegalStateException(
                        "channel " + channelId + " has no retained messages to verify.");
            }
            String lastSeq = "0";
            for (Map<String, Object> entry : items) {
                String encoded = (String) entry.get("payload");
                String decoded = new String(
                        Base64.getDecoder().decode(encoded), StandardCharsets.UTF_8);
                Map<String, Object> envelope = parseEnvelope(decoded);
                System.out.println(
                        "  pulled seq=" + entry.get("seq")
                                + " schema=" + envelope.get("schema")
                                + " v" + envelope.get("schemaVersion")
                                + " game=" + envelope.get("gameKey"));
                lastSeq = String.valueOf(entry.get("seq"));
            }
            AckDataMessagesRequest ack = new AckDataMessagesRequest();
            ack.setAckedSeq(lastSeq);
            client.getData().channelsAck(channelId, ack);
        } finally {
            try {
                client.getData().channelsDelete(channelId);
            } catch (Exception error) {
                System.err.println("  cleanup failed for " + channelId + ": " + error);
            }
        }
    }

    static String env(String name, String fallback) {
        String value = System.getenv(name);
        if (value == null || value.isBlank()) {
            value = fallback;
        }
        if (value == null || value.isBlank()) {
            throw new IllegalStateException(name + " is required.");
        }
        return value.trim();
    }

    static String gameKey() {
        String raw = env("IM_GAME_KEY", "sdkwork-demo").toLowerCase();
        String normalized = raw.replaceAll("[^a-z0-9._-]+", "-").replaceAll("^[^a-z0-9]+", "");
        return normalized.isEmpty() ? "sdkwork-demo" : normalized.substring(0, Math.min(64, normalized.length()));
    }

    public static void main(String[] args) throws Exception {
        String baseUrl = env("IM_BASE_URL", "http://127.0.0.1:28080");
        String authToken = env("IM_AUTH_TOKEN", null);
        String accessToken = env("IM_ACCESS_TOKEN", null);
        String peerId = env("IM_DEMO_PEER_ID", "2");
        String gameKey = gameKey();
        String suffix = Long.toString(System.currentTimeMillis(), 36);

        SdkworkImClient client = new SdkworkImClient(baseUrl);
        client.setAuthToken(authToken).setAccessToken(accessToken);
        System.out.println("IM data transfer game demo base=" + baseUrl + " game=" + gameKey);

        runScenario(
                client,
                new GameDataProfile(gameKey, "realtime-state", "game.demo.direct-state.v1")
                        .name(gameKey + "-direct-" + suffix)
                        .mode("direct")
                        .directPeerPrincipalId(peerId)
                        .allowedProtocols("udp", "tcp")
                        .ttlMs("15000"),
                Map.of("x", 10, "y", 20, "tick", 1),
                peerId,
                "udp");

        runScenario(
                client,
                new GameDataProfile(gameKey, "reliable-event", "game.demo.match-event.v1")
                        .name(gameKey + "-group-" + suffix)
                        .mode("group")
                        .allowedProtocols("tcp", "websocket", "http")
                        .maxMembers(8)
                        .maxRetainedMessages(128)
                        .metadata("demo.owner", "java-sdk"),
                Map.of("action", "move", "from", "e2", "to", "e4", "seq", 1),
                peerId,
                "tcp");

        Map<String, Object> snapshot = new LinkedHashMap<>();
        snapshot.put("room", "demo-room");
        snapshot.put("tick", 120);
        List<Map<String, Object>> entities = new ArrayList<>();
        for (int index = 0; index < 256; index++) {
            entities.add(Map.of("id", "e-" + index, "x", index % 32, "y", index / 32));
        }
        snapshot.put("entities", entities);
        runScenario(
                client,
                new GameDataProfile(gameKey, "bulk-snapshot", "game.demo.replay-snapshot.v1")
                        .name(gameKey + "-bulk-" + suffix)
                        .mode("group")
                        .allowedProtocols("tcp", "websocket", "http")
                        .maxPayloadBytes("1048576")
                        .maxRetainedMessages(16)
                        .metadata("demo.compression", "none"),
                snapshot,
                peerId,
                "tcp");

        runScenario(
                client,
                new GameDataProfile(gameKey, "broadcast-announcement", "game.demo.arena-notice.v1")
                        .name(gameKey + "-arena-" + suffix)
                        .mode("broadcast")
                        .allowedProtocols("tcp", "websocket")
                        .maxMembers(1024)
                        .metadata("demo.channel", "arena"),
                Map.of("event", "season-start", "season", 3),
                peerId,
                "websocket");

        System.out.println("\nIM data transfer game demo completed.");
    }
}
