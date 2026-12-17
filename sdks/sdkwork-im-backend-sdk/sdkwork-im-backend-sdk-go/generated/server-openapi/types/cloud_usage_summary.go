package types


type CloudUsageSummary struct {
	Period string `json:"period"`
	Metrics []CloudUsageMetric `json:"metrics"`
}
