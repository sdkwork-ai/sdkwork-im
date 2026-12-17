package types


type CloudMember struct {
	ConversationId string `json:"conversationId"`
	UserId string `json:"userId"`
	Role string `json:"role"`
	State string `json:"state"`
	Nickname string `json:"nickname"`
	MutedUntil string `json:"mutedUntil"`
	JoinedAt string `json:"joinedAt"`
}
