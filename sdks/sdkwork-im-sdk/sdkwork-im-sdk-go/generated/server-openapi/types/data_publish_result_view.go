package types


type DataPublishResultView struct {
	Duplicate bool `json:"duplicate"`
	DeliveredLinks string `json:"deliveredLinks"`
	DroppedLinks string `json:"droppedLinks"`
	Message DataMessageView `json:"message"`
}
