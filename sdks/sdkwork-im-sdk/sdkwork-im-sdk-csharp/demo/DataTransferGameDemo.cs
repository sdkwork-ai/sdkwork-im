using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using Sdkwork.Im.Sdk.Generated;
using Sdkwork.Im.Sdk.Generated.Models;

namespace Sdkwork.Im.Sdk.Demo;

public static class DataTransferGameDemo
{
    private const string GameKeyMetadataKey = "sdkwork.game.key";
    private const string ScenarioMetadataKey = "sdkwork.data.scenario";
    private const string SchemaMetadataKey = "sdkwork.data.schema";
    private const string SchemaVersionMetadataKey = "sdkwork.data.schemaVersion";
    private static readonly Regex ProfileToken = new("^[a-z0-9][a-z0-9._-]*$", RegexOptions.Compiled);

    private sealed record ScenarioDefaults(string Mode, string DeliveryClass, string[] AllowedProtocols);

    private sealed class GameDataProfile
    {
        public required string GameKey { get; init; }
        public required string Scenario { get; init; }
        public required string Schema { get; init; }
        public int SchemaVersion { get; init; } = 1;
        public string? Name { get; init; }
        public string? Mode { get; init; }
        public string? DirectPeerPrincipalId { get; init; }
        public string? DeliveryClass { get; init; }
        public List<string>? AllowedProtocols { get; init; }
        public string? TtlMs { get; init; }
        public int? MaxMembers { get; init; }
        public string? MaxPayloadBytes { get; init; }
        public int? MaxRetainedMessages { get; init; }
        public Dictionary<string, string> Metadata { get; init; } = new();

        private ScenarioDefaults Defaults() => Scenario switch
        {
            "realtime-state" => new("group", "realtime", new[] { "udp", "tcp", "quic", "websocket" }),
            "reliable-event" => new("group", "standard", new[] { "tcp", "quic", "websocket", "http" }),
            "bulk-snapshot" => new("group", "bulk", new[] { "tcp", "quic", "websocket", "http" }),
            "broadcast-announcement" => new("broadcast", "standard", new[] { "tcp", "websocket" }),
            _ => throw new ArgumentException($"unsupported data transfer scenario: {Scenario}"),
        };

        public (string Name, string Mode, string DeliveryClass, List<string> AllowedProtocols,
            string? DirectPeer, string? TtlMs, int? MaxMembers, string? MaxPayloadBytes,
            int? MaxRetainedMessages, Dictionary<string, string> Metadata, string GameKey,
            string Schema, int SchemaVersion) Resolve()
        {
            var gameKey = ValidateToken("gameKey", GameKey, 64);
            var schema = ValidateToken("schema", Schema, 128);
            var defaults = Defaults();
            if (SchemaVersion <= 0)
            {
                throw new ArgumentException("schemaVersion must be a positive integer.");
            }
            var mode = Mode ?? defaults.Mode;
            var deliveryClass = DeliveryClass ?? defaults.DeliveryClass;
            if (Scenario == "broadcast-announcement" && mode != "broadcast")
            {
                throw new ArgumentException("scenario broadcast-announcement requires mode \"broadcast\".");
            }
            if (mode == "direct" && string.IsNullOrWhiteSpace(DirectPeerPrincipalId))
            {
                throw new ArgumentException("directPeerPrincipalId is required for direct channels.");
            }
            ValidateTier(Scenario, deliveryClass);
            foreach (var reserved in new[]
                     {
                         GameKeyMetadataKey, ScenarioMetadataKey, SchemaMetadataKey, SchemaVersionMetadataKey,
                     })
            {
                if (Metadata.ContainsKey(reserved))
                {
                    throw new ArgumentException(
                        $"metadata key {reserved} is managed by the game data profile helper.");
                }
            }
            var protocols = AllowedProtocols is { Count: > 0 }
                ? new List<string>(AllowedProtocols)
                : new List<string>(defaults.AllowedProtocols);
            var metadata = new Dictionary<string, string>(Metadata)
            {
                [GameKeyMetadataKey] = gameKey,
                [ScenarioMetadataKey] = Scenario,
                [SchemaMetadataKey] = schema,
                [SchemaVersionMetadataKey] = SchemaVersion.ToString(),
            };
            var name = string.IsNullOrWhiteSpace(Name) ? $"{gameKey}-{Scenario}" : Name!.Trim();
            return (name, mode, deliveryClass, protocols, mode == "direct" ? DirectPeerPrincipalId?.Trim() : null,
                TtlMs, MaxMembers, MaxPayloadBytes, MaxRetainedMessages, metadata, gameKey, schema, SchemaVersion);
        }

        public CreateDataChannelRequest ToCreateRequest()
        {
            var resolved = Resolve();
            return new CreateDataChannelRequest
            {
                Name = resolved.Name,
                Mode = resolved.Mode,
                DeliveryClass = resolved.DeliveryClass,
                AllowedProtocols = resolved.AllowedProtocols,
                DirectPeerPrincipalId = resolved.DirectPeer,
                MaxMembers = resolved.MaxMembers,
                MaxPayloadBytes = resolved.MaxPayloadBytes,
                TtlMs = resolved.TtlMs,
                MaxRetainedMessages = resolved.MaxRetainedMessages,
                Metadata = resolved.Metadata,
            };
        }

        public Dictionary<string, object?> Envelope(object payload)
        {
            var resolved = Resolve();
            return new Dictionary<string, object?>
            {
                ["schema"] = resolved.Schema,
                ["schemaVersion"] = resolved.SchemaVersion,
                ["gameKey"] = resolved.GameKey,
                ["sentAtMs"] = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds().ToString(),
                ["payload"] = payload,
            };
        }
    }

    private static void ValidateTier(string scenario, string deliveryClass)
    {
        var expected = scenario switch
        {
            "realtime-state" => "realtime",
            "reliable-event" => "standard",
            "bulk-snapshot" => "bulk",
            "broadcast-announcement" => "standard",
            _ => throw new ArgumentException($"unsupported data transfer scenario: {scenario}"),
        };
        if (deliveryClass != expected)
        {
            throw new ArgumentException($"scenario {scenario} requires deliveryClass \"{expected}\".");
        }
    }

    private static string ValidateToken(string field, string value, int maxBytes)
    {
        var normalized = value.Trim();
        if (normalized.Length == 0
            || Encoding.UTF8.GetByteCount(normalized) > maxBytes
            || !ProfileToken.IsMatch(normalized))
        {
            throw new ArgumentException(
                $"{field} must match [a-z0-9][a-z0-9._-]* and contain 1 to {maxBytes} bytes.");
        }
        return normalized;
    }

    private static JsonElement AsElement(object? data)
    {
        if (data is JsonElement element)
        {
            return element;
        }
        return JsonSerializer.SerializeToElement(data);
    }

    private static JsonElement Item(object? data)
    {
        var root = AsElement(data);
        return root.ValueKind == JsonValueKind.Object && root.TryGetProperty("item", out var item)
            ? item
            : root;
    }

    private static string RequireChannelId(object? data)
    {
        var item = Item(data);
        if (item.TryGetProperty("channelId", out var id) && id.GetString() is { Length: > 0 } channelId)
        {
            return channelId;
        }
        throw new InvalidOperationException("create channel response did not include channelId.");
    }

    private static string Env(string name, string? fallback = null)
    {
        var value = Environment.GetEnvironmentVariable(name);
        if (string.IsNullOrWhiteSpace(value))
        {
            value = fallback;
        }
        if (string.IsNullOrWhiteSpace(value))
        {
            throw new InvalidOperationException($"{name} is required.");
        }
        return value.Trim();
    }

    private static string GameKey()
    {
        var raw = Env("IM_GAME_KEY", "sdkwork-demo").ToLowerInvariant();
        var normalized = Regex.Replace(raw, "[^a-z0-9._-]+", "-");
        normalized = Regex.Replace(normalized, "^[^a-z0-9]+", string.Empty);
        return normalized.Length == 0 ? "sdkwork-demo" : normalized[..Math.Min(64, normalized.Length)];
    }

    private static async Task RunScenarioAsync(
        SdkworkImClient client,
        GameDataProfile profile,
        object payload,
        string peerId,
        string protocol)
    {
        var resolved = profile.Resolve();
        Console.WriteLine($"\nScenario {profile.Scenario} ({resolved.Schema})");
        var created = await client.Data.ChannelsCreateAsync(profile.ToCreateRequest());
        var channelId = RequireChannelId(created?.Data);
        try
        {
            string? role = profile.Scenario == "broadcast-announcement"
                ? "subscriber"
                : resolved.Mode == "direct" ? null : "member";
            if (role != null)
            {
                await client.Data.ChannelsMembersCreateAsync(channelId, new AddDataMemberRequest
                {
                    PrincipalId = peerId,
                    Role = role,
                });
            }
            var envelopeJson = JsonSerializer.Serialize(profile.Envelope(payload));
            var published = await client.Data.ChannelsMessagesCreateAsync(channelId,
                new PublishDataMessageRequest
                {
                    ClientMessageId = $"{profile.Scenario}-{DateTimeOffset.UtcNow.ToUnixTimeMilliseconds()}",
                    DeliveryClass = resolved.DeliveryClass,
                    Protocol = protocol,
                    ContentType = "application/json",
                    Payload = Convert.ToBase64String(Encoding.UTF8.GetBytes(envelopeJson)),
                });
            var message = Item(published?.Data).GetProperty("message");
            Console.WriteLine(
                $"  published seq={message.GetProperty("seq").GetString()} " +
                $"bytes={message.GetProperty("payloadBytes").GetString()} " +
                $"contentType={message.GetProperty("contentType").GetString()}");

            var page = await client.Data.ChannelsMessagesListAsync(channelId, 20);
            var data = AsElement(page?.Data);
            var items = data.GetProperty("items");
            if (items.GetArrayLength() == 0)
            {
                throw new InvalidOperationException($"channel {channelId} has no retained messages to verify.");
            }
            var lastSeq = "0";
            foreach (var item in items.EnumerateArray())
            {
                var base64 = item.GetProperty("payload").GetString() ?? string.Empty;
                var decoded = Encoding.UTF8.GetString(Convert.FromBase64String(base64));
                using var document = JsonDocument.Parse(decoded);
                var root = document.RootElement;
                ValidateToken("gameKey", root.GetProperty("gameKey").GetString() ?? string.Empty, 64);
                ValidateToken("schema", root.GetProperty("schema").GetString() ?? string.Empty, 128);
                var version = root.GetProperty("schemaVersion").GetInt32();
                if (version <= 0)
                {
                    throw new InvalidOperationException("schemaVersion must be a positive integer.");
                }
                if (!root.TryGetProperty("payload", out _))
                {
                    throw new InvalidOperationException("game data envelope requires payload.");
                }
                Console.WriteLine(
                    $"  pulled seq={item.GetProperty("seq").GetString()} " +
                    $"schema={root.GetProperty("schema").GetString()} " +
                    $"v{version} game={root.GetProperty("gameKey").GetString()}");
                lastSeq = item.GetProperty("seq").GetString() ?? lastSeq;
            }
            await client.Data.ChannelsAckAsync(channelId, new AckDataMessagesRequest { AckedSeq = lastSeq });
        }
        finally
        {
            try
            {
                await client.Data.ChannelsDeleteAsync(channelId);
            }
            catch (Exception error)
            {
                Console.Error.WriteLine($"  cleanup failed for {channelId}: {error.Message}");
            }
        }
    }

    public static async Task Main()
    {
        var baseUrl = Env("IM_BASE_URL", "http://127.0.0.1:28080");
        var authToken = Env("IM_AUTH_TOKEN");
        var accessToken = Env("IM_ACCESS_TOKEN");
        var peerId = Env("IM_DEMO_PEER_ID", "2");
        var game = GameKey();
        var suffix = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds().ToString("x");
        var client = new SdkworkImClient(baseUrl);
        client.SetAuthToken(authToken).SetAccessToken(accessToken);
        Console.WriteLine($"IM data transfer game demo base={baseUrl} game={game}");

        await RunScenarioAsync(client,
            new GameDataProfile
            {
                GameKey = game,
                Scenario = "realtime-state",
                Schema = "game.demo.direct-state.v1",
                Name = $"{game}-direct-{suffix}",
                Mode = "direct",
                DirectPeerPrincipalId = peerId,
                AllowedProtocols = new() { "udp", "tcp" },
                TtlMs = "15000",
            },
            new Dictionary<string, object?> { ["x"] = 10, ["y"] = 20, ["tick"] = 1 },
            peerId,
            "udp");

        await RunScenarioAsync(client,
            new GameDataProfile
            {
                GameKey = game,
                Scenario = "reliable-event",
                Schema = "game.demo.match-event.v1",
                Name = $"{game}-group-{suffix}",
                Mode = "group",
                AllowedProtocols = new() { "tcp", "websocket", "http" },
                MaxMembers = 8,
                MaxRetainedMessages = 128,
                Metadata = new() { ["demo.owner"] = "csharp-sdk" },
            },
            new Dictionary<string, object?>
            {
                ["action"] = "move", ["from"] = "e2", ["to"] = "e4", ["seq"] = 1,
            },
            peerId,
            "tcp");

        var entities = Enumerable.Range(0, 256)
            .Select(index => new Dictionary<string, object?>
            {
                ["id"] = $"e-{index}",
                ["x"] = index % 32,
                ["y"] = index / 32,
            })
            .ToList();
        await RunScenarioAsync(client,
            new GameDataProfile
            {
                GameKey = game,
                Scenario = "bulk-snapshot",
                Schema = "game.demo.replay-snapshot.v1",
                Name = $"{game}-bulk-{suffix}",
                Mode = "group",
                AllowedProtocols = new() { "tcp", "websocket", "http" },
                MaxPayloadBytes = "1048576",
                MaxRetainedMessages = 16,
                Metadata = new() { ["demo.compression"] = "none" },
            },
            new Dictionary<string, object?>
            {
                ["room"] = "demo-room", ["tick"] = 120, ["entities"] = entities,
            },
            peerId,
            "tcp");

        await RunScenarioAsync(client,
            new GameDataProfile
            {
                GameKey = game,
                Scenario = "broadcast-announcement",
                Schema = "game.demo.arena-notice.v1",
                Name = $"{game}-arena-{suffix}",
                Mode = "broadcast",
                AllowedProtocols = new() { "tcp", "websocket" },
                MaxMembers = 1024,
                Metadata = new() { ["demo.channel"] = "arena" },
            },
            new Dictionary<string, object?> { ["event"] = "season-start", ["season"] = 3 },
            peerId,
            "websocket");

        Console.WriteLine("\nIM data transfer game demo completed.");
    }
}
