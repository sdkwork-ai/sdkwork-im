package types


type UpdateDataChannelRequest struct {
	Name string `json:"name"`
	DeliveryClass DataDeliveryClass `json:"deliveryClass"`
	AllowedProtocols []DataTransportProtocol `json:"allowedProtocols"`
	TtlMs string `json:"ttlMs"`
	MaxRetainedMessages int `json:"maxRetainedMessages"`
	Metadata map[string]string `json:"metadata"`
}
