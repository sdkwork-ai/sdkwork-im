package types


type ProviderBindingSnapshot struct {
	Status string `json:"status"`
	InterfaceVersion string `json:"interfaceVersion"`
	TenantId string `json:"tenantId"`
	EffectiveBindings []ProviderBindingItem `json:"effectiveBindings"`
	Precedence []string `json:"precedence"`
}
