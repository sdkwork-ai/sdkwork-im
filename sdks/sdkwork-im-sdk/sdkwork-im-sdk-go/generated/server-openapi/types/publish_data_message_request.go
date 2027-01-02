package types


type PublishDataMessageRequest struct {
	ClientMessageId string `json:"clientMessageId"`
	DeliveryClass DataDeliveryClass `json:"deliveryClass"`
	Protocol DataTransportProtocol `json:"protocol"`
	Priority int `json:"priority"`
	ContentType string `json:"contentType"`
	Payload string `json:"payload"`
	TtlMs string `json:"ttlMs"`
	ExcludeDeviceId string `json:"excludeDeviceId"`
}
