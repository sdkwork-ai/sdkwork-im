package types


type CloudDevice struct {
	DeviceId string `json:"deviceId"`
	UserId string `json:"userId"`
	DeviceName string `json:"deviceName"`
	DeviceType string `json:"deviceType"`
	OsVersion string `json:"osVersion"`
	ClientVersion string `json:"clientVersion"`
	Status string `json:"status"`
	CreatedAt string `json:"createdAt"`
	LastActiveAt string `json:"lastActiveAt"`
	RevokedAt string `json:"revokedAt"`
}
