package types


type CloudUpdateUserRequest struct {
	Nickname string `json:"nickname"`
	AvatarUrl string `json:"avatarUrl"`
	Gender string `json:"gender"`
	Profile map[string]interface{} `json:"profile"`
	CustomFields map[string]interface{} `json:"customFields"`
	Tags []string `json:"tags"`
	Status string `json:"status"`
}
