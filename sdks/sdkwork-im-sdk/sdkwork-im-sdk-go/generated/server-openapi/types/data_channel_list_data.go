package types


type DataChannelListData struct {
	Items []DataChannelView `json:"items"`
	PageInfo DataPageInfo `json:"pageInfo"`
}
