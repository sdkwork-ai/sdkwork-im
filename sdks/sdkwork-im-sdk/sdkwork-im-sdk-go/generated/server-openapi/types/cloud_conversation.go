package types


type CloudConversation struct {
	ConversationId string `json:"conversationId"`
	ConversationType string `json:"conversationType"`
	Name string `json:"name"`
	AvatarUrl string `json:"avatarUrl"`
	Announcement string `json:"announcement"`
	OwnerUserId string `json:"ownerUserId"`
	MemberCount string `json:"memberCount"`
	MaxMembers string `json:"maxMembers"`
	Status string `json:"status"`
	PeerUserId string `json:"peerUserId"`
	LastMessageId string `json:"lastMessageId"`
	LastMessageSeq string `json:"lastMessageSeq"`
	LastMessageAt string `json:"lastMessageAt"`
	LastMessageSummary string `json:"lastMessageSummary"`
	UnreadCount string `json:"unreadCount"`
	Pinned bool `json:"pinned"`
	Muted bool `json:"muted"`
	CreatedAt string `json:"createdAt"`
	UpdatedAt string `json:"updatedAt"`
}
