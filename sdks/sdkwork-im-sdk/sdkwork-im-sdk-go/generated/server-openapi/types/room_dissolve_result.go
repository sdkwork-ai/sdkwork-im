package types


type RoomDissolveResult struct {
	RoomId string `json:"roomId"`
	ConversationId string `json:"conversationId"`
	Accepted bool `json:"accepted"`
	Status string `json:"status"`
	EventId string `json:"eventId"`
	ArchivedAt string `json:"archivedAt"`
}
