package types


type CloudCreateCredentialRequest struct {
	Kind string `json:"kind"`
	Name string `json:"name"`
	Scopes []string `json:"scopes"`
	ExpiresAt string `json:"expiresAt"`
}
