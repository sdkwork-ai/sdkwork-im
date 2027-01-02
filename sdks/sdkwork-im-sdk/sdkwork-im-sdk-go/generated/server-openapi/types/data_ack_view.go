package types


type DataAckView struct {
	ChannelId string `json:"channelId"`
	AckedSeq string `json:"ackedSeq"`
	TrimmedThroughSeq string `json:"trimmedThroughSeq"`
}
