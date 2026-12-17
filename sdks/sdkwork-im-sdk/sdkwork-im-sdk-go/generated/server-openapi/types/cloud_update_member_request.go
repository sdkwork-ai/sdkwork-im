package types


type CloudUpdateMemberRequest struct {
	Role string `json:"role"`
	Nickname string `json:"nickname"`
	MutedUntil string `json:"mutedUntil"`
}
