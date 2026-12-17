package types


type CloudUpdateApplicationRequest struct {
	Name string `json:"name"`
	Description string `json:"description"`
	IconUrl string `json:"iconUrl"`
	AppType string `json:"appType"`
	Status string `json:"status"`
	Settings map[string]interface{} `json:"settings"`
}
