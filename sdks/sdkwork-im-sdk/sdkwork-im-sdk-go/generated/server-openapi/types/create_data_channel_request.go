package types


type CreateDataChannelRequest struct {
	Name string `json:"name"`
	Mode DataChannelMode `json:"mode"`
	DeliveryClass DataDeliveryClass `json:"deliveryClass"`
	AllowedProtocols []DataTransportProtocol `json:"allowedProtocols"`
	DirectPeerPrincipalId string `json:"directPeerPrincipalId"`
	DirectPeerPrincipalKind string `json:"directPeerPrincipalKind"`
	MaxMembers int `json:"maxMembers"`
	MaxPayloadBytes string `json:"maxPayloadBytes"`
	TtlMs string `json:"ttlMs"`
	MaxRetainedMessages int `json:"maxRetainedMessages"`
	Metadata map[string]string `json:"metadata"`
}
