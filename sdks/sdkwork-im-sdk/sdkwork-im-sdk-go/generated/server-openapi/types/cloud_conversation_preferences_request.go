package types


type CloudConversationPreferencesRequest struct {
	Pinned bool `json:"pinned"`
	Muted bool `json:"muted"`
	Hidden bool `json:"hidden"`
}
