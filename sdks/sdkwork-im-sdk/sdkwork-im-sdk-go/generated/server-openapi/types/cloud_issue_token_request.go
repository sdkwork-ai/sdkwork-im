package types


type CloudIssueTokenRequest struct {
	DeviceId string `json:"deviceId"`
	DeviceName string `json:"deviceName"`
	DeviceType string `json:"deviceType"`
	OsVersion string `json:"osVersion"`
	ClientVersion string `json:"clientVersion"`
	ExpiresInSeconds string `json:"expiresInSeconds"`
}
