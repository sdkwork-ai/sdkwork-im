package types


type CloudUser struct {
	UserId string `json:"userId"`
	Nickname string `json:"nickname"`
	AvatarUrl string `json:"avatarUrl"`
	Gender string `json:"gender"`
	Profile map[string]interface{} `json:"profile"`
	CustomFields map[string]interface{} `json:"customFields"`
	Tags []string `json:"tags"`
	Status string `json:"status"`
	PlatformUserId string `json:"platformUserId"`
	CreatedAt string `json:"createdAt"`
	UpdatedAt string `json:"updatedAt"`
	LastActiveAt string `json:"lastActiveAt"`
	DeactivatedAt string `json:"deactivatedAt"`
}
