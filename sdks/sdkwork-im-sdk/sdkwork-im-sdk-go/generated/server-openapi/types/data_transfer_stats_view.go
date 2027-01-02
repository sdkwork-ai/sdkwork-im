package types


type DataTransferStatsView struct {
	ChannelCount string `json:"channelCount"`
	ActiveLinkCount string `json:"activeLinkCount"`
	TotalChannelsCreated string `json:"totalChannelsCreated"`
	TotalChannelsDeleted string `json:"totalChannelsDeleted"`
	TotalMessagesPublished string `json:"totalMessagesPublished"`
	TotalMessageBytes string `json:"totalMessageBytes"`
	TotalDeliveries string `json:"totalDeliveries"`
	TotalRealtimeDropped string `json:"totalRealtimeDropped"`
	TotalBackpressureDropped string `json:"totalBackpressureDropped"`
	TotalRateLimited string `json:"totalRateLimited"`
	TotalDuplicates string `json:"totalDuplicates"`
	TotalTrimmedMessages string `json:"totalTrimmedMessages"`
	PendingMessages string `json:"pendingMessages"`
}
