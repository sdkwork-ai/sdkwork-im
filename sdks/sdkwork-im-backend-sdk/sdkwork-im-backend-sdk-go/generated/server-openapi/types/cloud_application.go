package types


type CloudApplication struct {
	ApplicationId string `json:"applicationId"`
	AppKey string `json:"appKey"`
	Name string `json:"name"`
	Description string `json:"description"`
	IconUrl string `json:"iconUrl"`
	AppType string `json:"appType"`
	Status string `json:"status"`
	Environments []CloudEnvironment `json:"environments"`
	CreatedBy string `json:"createdBy"`
	CreatedAt string `json:"createdAt"`
	UpdatedAt string `json:"updatedAt"`
	DisabledAt string `json:"disabledAt"`
}
