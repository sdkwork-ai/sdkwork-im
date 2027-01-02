package types


type DataChannelView struct {
	ChannelId string `json:"channelId"`
	TenantId string `json:"tenantId"`
	OrganizationId string `json:"organizationId"`
	Name string `json:"name"`
	Mode DataChannelMode `json:"mode"`
	DeliveryClass DataDeliveryClass `json:"deliveryClass"`
	AllowedProtocols []DataTransportProtocol `json:"allowedProtocols"`
	MaxMembers int `json:"maxMembers"`
	MaxPayloadBytes string `json:"maxPayloadBytes"`
	TtlMs string `json:"ttlMs"`
	MaxRetainedMessages int `json:"maxRetainedMessages"`
	CreatedBy string `json:"createdBy"`
	CreatedAtMs string `json:"createdAtMs"`
	UpdatedAtMs string `json:"updatedAtMs"`
	Metadata map[string]string `json:"metadata"`
}
