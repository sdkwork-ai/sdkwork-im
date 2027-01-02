package types


type CloudGameRoom struct {
	RoomId string `json:"roomId"`
	ConversationId string `json:"conversationId"`
	GameId string `json:"gameId"`
	Name string `json:"name"`
	OwnerUserId string `json:"ownerUserId"`
	Status string `json:"status"`
	MemberCount string `json:"memberCount"`
	MaxMembers string `json:"maxMembers"`
	Metadata map[string]interface{} `json:"metadata"`
	CreatedAt string `json:"createdAt"`
	UpdatedAt string `json:"updatedAt"`
	DissolvedAt string `json:"dissolvedAt"`
}
