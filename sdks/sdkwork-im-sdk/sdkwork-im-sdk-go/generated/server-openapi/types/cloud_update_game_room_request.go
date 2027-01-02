package types


type CloudUpdateGameRoomRequest struct {
	Name string `json:"name"`
	MaxMembers string `json:"maxMembers"`
	Metadata map[string]interface{} `json:"metadata"`
}
