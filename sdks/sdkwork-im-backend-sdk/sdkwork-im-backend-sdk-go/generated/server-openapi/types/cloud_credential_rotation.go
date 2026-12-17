package types


type CloudCredentialRotation struct {
	Accepted bool `json:"accepted"`
	ResourceId string `json:"resourceId"`
	Status string `json:"status"`
	Credential CloudCredential `json:"credential"`
	Secret string `json:"secret"`
}
