package types


type DataMemberView struct {
	ChannelId string `json:"channelId"`
	PrincipalId string `json:"principalId"`
	PrincipalKind string `json:"principalKind"`
	Role DataMemberRole `json:"role"`
	JoinedAtMs string `json:"joinedAtMs"`
}
