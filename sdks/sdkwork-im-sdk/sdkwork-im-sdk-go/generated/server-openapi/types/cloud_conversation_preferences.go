package types


type CloudConversationPreferences struct {
	ConversationId string `json:"conversationId"`
	Pinned bool `json:"pinned"`
	Muted bool `json:"muted"`
	Hidden bool `json:"hidden"`
}
