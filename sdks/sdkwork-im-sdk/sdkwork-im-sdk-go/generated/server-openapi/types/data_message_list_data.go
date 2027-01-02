package types


type DataMessageListData struct {
	ChannelId string `json:"channelId"`
	Items []DataMessageView `json:"items"`
	PageInfo DataPageInfo `json:"pageInfo"`
	TrimmedThroughSeq string `json:"trimmedThroughSeq"`
	AckedSeq string `json:"ackedSeq"`
}
