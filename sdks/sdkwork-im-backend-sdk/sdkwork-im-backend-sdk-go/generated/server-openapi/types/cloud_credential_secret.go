package types


type CloudCredentialSecret struct {
	Credential CloudCredential `json:"credential"`
	Secret string `json:"secret"`
}
