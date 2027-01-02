package types


type CloudCreateGameRoomRequest struct {
	GameId string `json:"gameId"`
	Name string `json:"name"`
	OwnerUserId string `json:"ownerUserId"`
	MemberUserIds []string `json:"memberUserIds"`
	MaxMembers string `json:"maxMembers"`
	Metadata map[string]interface{} `json:"metadata"`
}
