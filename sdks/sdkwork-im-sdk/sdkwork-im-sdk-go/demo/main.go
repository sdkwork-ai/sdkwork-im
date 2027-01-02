package main

import (
	"encoding/base64"
	"encoding/json"
	"fmt"
	"os"
	"regexp"
	"strings"
	"time"

	im "github.com/sdkwork/im-sdk-generated"
	"github.com/sdkwork/im-sdk-generated/types"
)

const (
	gameKeyMetadataKey       = "sdkwork.game.key"
	scenarioMetadataKey      = "sdkwork.data.scenario"
	schemaMetadataKey        = "sdkwork.data.schema"
	schemaVersionMetadataKey = "sdkwork.data.schemaVersion"
)

var profileTokenPattern = regexp.MustCompile(`^[a-z0-9][a-z0-9._-]*$`)

type scenarioDefaults struct {
	mode             string
	deliveryClass    string
	allowedProtocols []string
}

func defaultsFor(scenario string) (scenarioDefaults, error) {
	switch scenario {
	case "realtime-state":
		return scenarioDefaults{"group", "realtime", []string{"udp", "tcp", "quic", "websocket"}}, nil
	case "reliable-event":
		return scenarioDefaults{"group", "standard", []string{"tcp", "quic", "websocket", "http"}}, nil
	case "bulk-snapshot":
		return scenarioDefaults{"group", "bulk", []string{"tcp", "quic", "websocket", "http"}}, nil
	case "broadcast-announcement":
		return scenarioDefaults{"broadcast", "standard", []string{"tcp", "websocket"}}, nil
	default:
		return scenarioDefaults{}, fmt.Errorf("unsupported data transfer scenario: %s", scenario)
	}
}

func validateToken(field, value string, maxBytes int) (string, error) {
	normalized := strings.TrimSpace(value)
	if normalized == "" || len([]byte(normalized)) > maxBytes || !profileTokenPattern.MatchString(normalized) {
		return "", fmt.Errorf("%s must match [a-z0-9][a-z0-9._-]* and contain 1 to %d bytes", field, maxBytes)
	}
	return normalized, nil
}

// GameDataProfile mirrors the TypeScript/Flutter/Python/Java profile helper.
type GameDataProfile struct {
	GameKey             string
	Scenario            string
	Schema              string
	SchemaVersion       int
	Name                string
	Mode                string
	DirectPeerPrincipal string
	DeliveryClass       string
	AllowedProtocols    []string
	TtlMs               string
	MaxMembers          int
	MaxPayloadBytes     string
	MaxRetainedMessages int
	Metadata            map[string]string
}

type resolvedProfile struct {
	gameKey             string
	scenario            string
	schema              string
	schemaVersion       int
	name                string
	mode                string
	directPeerPrincipal string
	deliveryClass       string
	allowedProtocols    []string
	ttlMs               string
	maxMembers          int
	maxPayloadBytes     string
	maxRetainedMessages int
	metadata            map[string]string
}

func (p GameDataProfile) resolve() (resolvedProfile, error) {
	gameKey, err := validateToken("gameKey", p.GameKey, 64)
	if err != nil {
		return resolvedProfile{}, err
	}
	schema, err := validateToken("schema", p.Schema, 128)
	if err != nil {
		return resolvedProfile{}, err
	}
	defaults, err := defaultsFor(p.Scenario)
	if err != nil {
		return resolvedProfile{}, err
	}
	version := p.SchemaVersion
	if version == 0 {
		version = 1
	}
	if version < 0 {
		return resolvedProfile{}, fmt.Errorf("schemaVersion must be a positive integer")
	}
	mode := p.Mode
	if mode == "" {
		mode = defaults.mode
	}
	deliveryClass := p.DeliveryClass
	if deliveryClass == "" {
		deliveryClass = defaults.deliveryClass
	}
	if p.Scenario == "broadcast-announcement" && mode != "broadcast" {
		return resolvedProfile{}, fmt.Errorf("scenario broadcast-announcement requires mode \"broadcast\"")
	}
	if mode == "direct" && strings.TrimSpace(p.DirectPeerPrincipal) == "" {
		return resolvedProfile{}, fmt.Errorf("directPeerPrincipalId is required for direct channels")
	}
	switch p.Scenario {
	case "realtime-state":
		if deliveryClass != "realtime" {
			return resolvedProfile{}, fmt.Errorf("scenario realtime-state requires deliveryClass \"realtime\"")
		}
	case "reliable-event":
		if deliveryClass != "standard" {
			return resolvedProfile{}, fmt.Errorf("scenario reliable-event requires deliveryClass \"standard\"")
		}
	case "bulk-snapshot":
		if deliveryClass != "bulk" {
			return resolvedProfile{}, fmt.Errorf("scenario bulk-snapshot requires deliveryClass \"bulk\"")
		}
	case "broadcast-announcement":
		if deliveryClass != "standard" {
			return resolvedProfile{}, fmt.Errorf("scenario broadcast-announcement requires deliveryClass \"standard\"")
		}
	}
	for _, reserved := range []string{gameKeyMetadataKey, scenarioMetadataKey, schemaMetadataKey, schemaVersionMetadataKey} {
		if _, exists := p.Metadata[reserved]; exists {
			return resolvedProfile{}, fmt.Errorf("metadata key %s is managed by the game profile helper", reserved)
		}
	}
	protocols := append([]string(nil), p.AllowedProtocols...)
	if len(protocols) == 0 {
		protocols = append(protocols, defaults.allowedProtocols...)
	}
	if len(protocols) == 0 {
		return resolvedProfile{}, fmt.Errorf("allowedProtocols must not be empty")
	}
	metadata := make(map[string]string, len(p.Metadata)+4)
	for key, value := range p.Metadata {
		metadata[key] = value
	}
	metadata[gameKeyMetadataKey] = gameKey
	metadata[scenarioMetadataKey] = p.Scenario
	metadata[schemaMetadataKey] = schema
	metadata[schemaVersionMetadataKey] = fmt.Sprintf("%d", version)
	name := strings.TrimSpace(p.Name)
	if name == "" {
		name = fmt.Sprintf("%s-%s", gameKey, p.Scenario)
	}
	directPeer := ""
	if mode == "direct" {
		directPeer = strings.TrimSpace(p.DirectPeerPrincipal)
	}
	return resolvedProfile{
		gameKey:             gameKey,
		scenario:            p.Scenario,
		schema:              schema,
		schemaVersion:       version,
		name:                name,
		mode:                mode,
		directPeerPrincipal: directPeer,
		deliveryClass:       deliveryClass,
		allowedProtocols:    protocols,
		ttlMs:               p.TtlMs,
		maxMembers:          p.MaxMembers,
		maxPayloadBytes:     p.MaxPayloadBytes,
		maxRetainedMessages: p.MaxRetainedMessages,
		metadata:            metadata,
	}, nil
}

func (p GameDataProfile) createRequest() (types.CreateDataChannelRequest, error) {
	resolved, err := p.resolve()
	if err != nil {
		return types.CreateDataChannelRequest{}, err
	}
	protocols := make([]types.DataTransportProtocol, 0, len(resolved.allowedProtocols))
	for _, protocol := range resolved.allowedProtocols {
		protocols = append(protocols, types.DataTransportProtocol(protocol))
	}
	return types.CreateDataChannelRequest{
		Name:                    resolved.name,
		Mode:                    types.DataChannelMode(resolved.mode),
		DeliveryClass:           types.DataDeliveryClass(resolved.deliveryClass),
		AllowedProtocols:        protocols,
		DirectPeerPrincipalId:   resolved.directPeerPrincipal,
		DirectPeerPrincipalKind: "user",
		MaxMembers:              resolved.maxMembers,
		MaxPayloadBytes:         resolved.maxPayloadBytes,
		TtlMs:                   resolved.ttlMs,
		MaxRetainedMessages:     resolved.maxRetainedMessages,
		Metadata:                resolved.metadata,
	}, nil
}

func (p GameDataProfile) envelope(payload interface{}) (map[string]interface{}, error) {
	resolved, err := p.resolve()
	if err != nil {
		return nil, err
	}
	return map[string]interface{}{
		"schema":        resolved.schema,
		"schemaVersion": resolved.schemaVersion,
		"gameKey":       resolved.gameKey,
		"sentAtMs":      fmt.Sprintf("%d", time.Now().UnixMilli()),
		"payload":       payload,
	}, nil
}

func parseEnvelope(value map[string]interface{}) error {
	if _, err := validateToken("gameKey", fmt.Sprintf("%v", value["gameKey"]), 64); err != nil {
		return err
	}
	if _, err := validateToken("schema", fmt.Sprintf("%v", value["schema"]), 128); err != nil {
		return err
	}
	if version, ok := value["schemaVersion"].(float64); !ok || version <= 0 {
		return fmt.Errorf("schemaVersion must be a positive integer")
	}
	if sentAt, ok := value["sentAtMs"].(string); !ok || !regexp.MustCompile(`^[0-9]+$`).MatchString(sentAt) {
		return fmt.Errorf("sentAtMs must be a non-negative decimal int64 string")
	}
	if _, exists := value["payload"]; !exists {
		return fmt.Errorf("game data envelope requires payload")
	}
	return nil
}

func decodeData(data interface{}) map[string]interface{} {
	raw, err := json.Marshal(data)
	if err != nil {
		return map[string]interface{}{}
	}
	var decoded map[string]interface{}
	if err := json.Unmarshal(raw, &decoded); err != nil {
		return map[string]interface{}{}
	}
	return decoded
}

func responseItem(data interface{}) map[string]interface{} {
	root := decodeData(data)
	if item, ok := root["item"].(map[string]interface{}); ok {
		return item
	}
	return root
}

func env(name, fallback string) string {
	value := strings.TrimSpace(os.Getenv(name))
	if value == "" {
		value = strings.TrimSpace(fallback)
	}
	if value == "" {
		panic(fmt.Sprintf("%s is required", name))
	}
	return value
}

func gameKey() string {
	raw := strings.ToLower(env("IM_GAME_KEY", "sdkwork-demo"))
	normalized := regexp.MustCompile(`[^a-z0-9._-]+`).ReplaceAllString(raw, "-")
	normalized = regexp.MustCompile(`^[^a-z0-9]+`).ReplaceAllString(normalized, "")
	if normalized == "" {
		return "sdkwork-demo"
	}
	if len(normalized) > 64 {
		return normalized[:64]
	}
	return normalized
}

func runScenario(client *im.SdkworkImClient, profile GameDataProfile, payload interface{}, peerID, protocol string) error {
	resolved, err := profile.resolve()
	if err != nil {
		return err
	}
	fmt.Printf("\nScenario %s (%s)\n", resolved.scenario, resolved.schema)
	request, err := profile.createRequest()
	if err != nil {
		return err
	}
	created, err := client.Data.ChannelsCreate(request)
	if err != nil {
		return err
	}
	channelID, _ := responseItem(created.Data)["channelId"].(string)
	if channelID == "" {
		return fmt.Errorf("create channel response did not include channelId")
	}
	defer func() {
		if _, deleteErr := client.Data.ChannelsDelete(channelID); deleteErr != nil {
			fmt.Fprintf(os.Stderr, "  cleanup failed for %s: %v\n", channelID, deleteErr)
		}
	}()

	role := ""
	if resolved.scenario == "broadcast-announcement" {
		role = "subscriber"
	} else if resolved.mode != "direct" {
		role = "member"
	}
	if role != "" {
		if _, err := client.Data.ChannelsMembersCreate(channelID, types.AddDataMemberRequest{
			PrincipalId: peerID,
			Role:        types.DataMemberRole(role),
		}); err != nil {
			return err
		}
	}

	envelope, err := profile.envelope(payload)
	if err != nil {
		return err
	}
	encoded, err := json.Marshal(envelope)
	if err != nil {
		return err
	}
	published, err := client.Data.ChannelsMessagesCreate(channelID, types.PublishDataMessageRequest{
		ClientMessageId: fmt.Sprintf("%s-%d", resolved.scenario, time.Now().UnixMilli()),
		DeliveryClass:   types.DataDeliveryClass(resolved.deliveryClass),
		Protocol:        types.DataTransportProtocol(protocol),
		ContentType:     "application/json",
		Payload:         base64.StdEncoding.EncodeToString(encoded),
	})
	if err != nil {
		return err
	}
	message := decodeData(responseItem(published.Data)["message"])
	fmt.Printf("  published seq=%v bytes=%v contentType=%v\n", message["seq"], message["payloadBytes"], message["contentType"])

	pageSize := 20
	page, err := client.Data.ChannelsMessagesList(channelID, &pageSize, nil)
	if err != nil {
		return err
	}
	pageData := decodeData(page.Data)
	items, _ := pageData["items"].([]interface{})
	if len(items) == 0 {
		return fmt.Errorf("channel %s has no retained messages to verify", channelID)
	}
	lastSeq := "0"
	for _, rawItem := range items {
		item, _ := rawItem.(map[string]interface{})
		encodedPayload, _ := item["payload"].(string)
		decoded, err := base64.StdEncoding.DecodeString(encodedPayload)
		if err != nil {
			return err
		}
		var envelopeValue map[string]interface{}
		if err := json.Unmarshal(decoded, &envelopeValue); err != nil {
			return err
		}
		if err := parseEnvelope(envelopeValue); err != nil {
			return err
		}
		fmt.Printf("  pulled seq=%v schema=%v v%v game=%v\n", item["seq"], envelopeValue["schema"], envelopeValue["schemaVersion"], envelopeValue["gameKey"])
		lastSeq = fmt.Sprintf("%v", item["seq"])
	}
	_, err = client.Data.ChannelsAck(channelID, types.AckDataMessagesRequest{AckedSeq: lastSeq})
	return err
}

func main() {
	baseURL := env("IM_BASE_URL", "http://127.0.0.1:28080")
	authToken := env("IM_AUTH_TOKEN", "")
	accessToken := env("IM_ACCESS_TOKEN", "")
	peerID := env("IM_DEMO_PEER_ID", "2")
	game := gameKey()
	suffix := fmt.Sprintf("%x", time.Now().UnixMilli())

	client := im.NewSdkworkImClient(baseURL)
	client.SetAuthToken(authToken)
	client.SetAccessToken(accessToken)
	fmt.Printf("IM data transfer game demo base=%s game=%s\n", baseURL, game)

	scenarios := []struct {
		profile  GameDataProfile
		payload  interface{}
		protocol string
	}{
		{
			profile: GameDataProfile{
				GameKey:             game,
				Scenario:            "realtime-state",
				Schema:              "game.demo.direct-state.v1",
				Name:                game + "-direct-" + suffix,
				Mode:                "direct",
				DirectPeerPrincipal: peerID,
				AllowedProtocols:    []string{"udp", "tcp"},
				TtlMs:               "15000",
			},
			payload:  map[string]interface{}{"x": 10, "y": 20, "tick": 1},
			protocol: "udp",
		},
		{
			profile: GameDataProfile{
				GameKey:             game,
				Scenario:            "reliable-event",
				Schema:              "game.demo.match-event.v1",
				Name:                game + "-group-" + suffix,
				Mode:                "group",
				AllowedProtocols:    []string{"tcp", "websocket", "http"},
				MaxMembers:          8,
				MaxRetainedMessages: 128,
				Metadata:            map[string]string{"demo.owner": "go-sdk"},
			},
			payload:  map[string]interface{}{"action": "move", "from": "e2", "to": "e4", "seq": 1},
			protocol: "tcp",
		},
		{
			profile: GameDataProfile{
				GameKey:             game,
				Scenario:            "bulk-snapshot",
				Schema:              "game.demo.replay-snapshot.v1",
				Name:                game + "-bulk-" + suffix,
				Mode:                "group",
				AllowedProtocols:    []string{"tcp", "websocket", "http"},
				MaxPayloadBytes:     "1048576",
				MaxRetainedMessages: 16,
				Metadata:            map[string]string{"demo.compression": "none"},
			},
			payload:  map[string]interface{}{"room": "demo-room", "tick": 120, "entities": make([]map[string]interface{}, 0)},
			protocol: "tcp",
		},
		{
			profile: GameDataProfile{
				GameKey:          game,
				Scenario:         "broadcast-announcement",
				Schema:           "game.demo.arena-notice.v1",
				Name:             game + "-arena-" + suffix,
				Mode:             "broadcast",
				AllowedProtocols: []string{"tcp", "websocket"},
				MaxMembers:       1024,
				Metadata:         map[string]string{"demo.channel": "arena"},
			},
			payload:  map[string]interface{}{"event": "season-start", "season": 3},
			protocol: "websocket",
		},
	}
	entities := make([]map[string]interface{}, 0, 256)
	for index := 0; index < 256; index++ {
		entities = append(entities, map[string]interface{}{
			"id": fmt.Sprintf("e-%d", index),
			"x":  index % 32,
			"y":  index / 32,
		})
	}
	scenarios[2].payload.(map[string]interface{})["entities"] = entities

	for _, scenario := range scenarios {
		if err := runScenario(client, scenario.profile, scenario.payload, peerID, scenario.protocol); err != nil {
			fmt.Fprintf(os.Stderr, "scenario %s failed: %v\n", scenario.profile.Scenario, err)
			os.Exit(1)
		}
	}
	fmt.Println("\nIM data transfer game demo completed.")
}
