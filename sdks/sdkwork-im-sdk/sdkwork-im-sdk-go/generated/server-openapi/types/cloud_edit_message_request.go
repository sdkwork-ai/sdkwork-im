package types


type CloudEditMessageRequest struct {
	MessageType string `json:"messageType"`
	Payload map[string]interface{} `json:"payload"`
}
