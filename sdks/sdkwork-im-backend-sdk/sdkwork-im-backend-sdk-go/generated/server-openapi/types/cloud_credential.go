package types


type CloudCredential struct {
	CredentialId string `json:"credentialId"`
	ApplicationId string `json:"applicationId"`
	Environment string `json:"environment"`
	Kind string `json:"kind"`
	Name string `json:"name"`
	SecretPrefix string `json:"secretPrefix"`
	Scopes []string `json:"scopes"`
	Status string `json:"status"`
	CreatedBy string `json:"createdBy"`
	CreatedAt string `json:"createdAt"`
	LastUsedAt string `json:"lastUsedAt"`
	ExpiresAt string `json:"expiresAt"`
	RevokedAt string `json:"revokedAt"`
}
