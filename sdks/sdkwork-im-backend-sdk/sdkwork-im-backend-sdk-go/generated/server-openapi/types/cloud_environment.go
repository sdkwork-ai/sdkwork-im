package types


type CloudEnvironment struct {
	Environment string `json:"environment"`
	Status string `json:"status"`
	Settings map[string]interface{} `json:"settings"`
	CreatedAt string `json:"createdAt"`
	UpdatedAt string `json:"updatedAt"`
}
