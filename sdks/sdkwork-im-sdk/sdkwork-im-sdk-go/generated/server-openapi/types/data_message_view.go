package types


type DataMessageView struct {
	MessageId string `json:"messageId"`
	ChannelId string `json:"channelId"`
	Seq string `json:"seq"`
	SenderPrincipalId string `json:"senderPrincipalId"`
	SenderPrincipalKind string `json:"senderPrincipalKind"`
	SenderDeviceId string `json:"senderDeviceId"`
	ClientMessageId string `json:"clientMessageId"`
	DeliveryClass DataDeliveryClass `json:"deliveryClass"`
	Protocol DataTransportProtocol `json:"protocol"`
	Priority int `json:"priority"`
	ContentType string `json:"contentType"`
	Payload string `json:"payload"`
	PayloadBytes string `json:"payloadBytes"`
	CreatedAtMs string `json:"createdAtMs"`
	ExpiresAtMs string `json:"expiresAtMs"`
	Checksum string `json:"checksum"`
}
