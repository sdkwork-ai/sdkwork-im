package types


type CloudToken struct {
	UserId string `json:"userId"`
	SessionId string `json:"sessionId"`
	DeviceId string `json:"deviceId"`
	Token string `json:"token"`
	ExpiresAt string `json:"expiresAt"`
}
