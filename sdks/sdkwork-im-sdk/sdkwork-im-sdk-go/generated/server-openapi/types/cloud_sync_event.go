package types


type CloudSyncEvent struct {
	EventSeq string `json:"eventSeq"`
	EventType string `json:"eventType"`
	ConversationId string `json:"conversationId"`
	MessageId string `json:"messageId"`
	Payload map[string]interface{} `json:"payload"`
	CreatedAt string `json:"createdAt"`
}
