package types


type CloudSendMessageRequest struct {
	MessageType string `json:"messageType"`
	Payload map[string]interface{} `json:"payload"`
	ClientMsgId string `json:"clientMsgId"`
	ReplyToMessageId string `json:"replyToMessageId"`
	SenderUserId string `json:"senderUserId"`
	ConversationId string `json:"conversationId"`
}
