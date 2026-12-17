package types


type CloudMessage struct {
	ConversationId string `json:"conversationId"`
	MessageId string `json:"messageId"`
	MessageSeq string `json:"messageSeq"`
	SenderKind string `json:"senderKind"`
	SenderUserId string `json:"senderUserId"`
	ClientMsgId string `json:"clientMsgId"`
	MessageType string `json:"messageType"`
	Payload map[string]interface{} `json:"payload"`
	ReplyToMessageId string `json:"replyToMessageId"`
	Status string `json:"status"`
	CreatedAt string `json:"createdAt"`
	UpdatedAt string `json:"updatedAt"`
	EditedAt string `json:"editedAt"`
	RecalledAt string `json:"recalledAt"`
}
