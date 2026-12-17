package types


type CloudCreateGroupConversationRequest struct {
	Name string `json:"name"`
	MemberUserIds []string `json:"memberUserIds"`
	MaxMembers string `json:"maxMembers"`
	AvatarUrl string `json:"avatarUrl"`
	OwnerUserId string `json:"ownerUserId"`
}
