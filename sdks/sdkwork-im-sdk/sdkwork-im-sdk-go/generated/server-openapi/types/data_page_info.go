package types


type DataPageInfo struct {
	Mode string `json:"mode"`
	NextCursor string `json:"nextCursor"`
	HasMore bool `json:"hasMore"`
}
