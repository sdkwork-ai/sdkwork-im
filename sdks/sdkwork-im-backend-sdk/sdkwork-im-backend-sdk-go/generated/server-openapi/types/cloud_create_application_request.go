package types


type CloudCreateApplicationRequest struct {
	AppKey string `json:"appKey"`
	Name string `json:"name"`
	Description string `json:"description"`
	IconUrl string `json:"iconUrl"`
	AppType string `json:"appType"`
	Settings map[string]interface{} `json:"settings"`
}
