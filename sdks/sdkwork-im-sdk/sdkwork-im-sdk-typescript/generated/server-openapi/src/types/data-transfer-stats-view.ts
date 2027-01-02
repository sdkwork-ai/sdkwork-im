export interface DataTransferStatsView {
  channelCount: string;
  activeLinkCount: string;
  totalChannelsCreated: string;
  totalChannelsDeleted: string;
  totalMessagesPublished: string;
  totalMessageBytes: string;
  totalDeliveries: string;
  totalRealtimeDropped: string;
  totalBackpressureDropped: string;
  totalRateLimited: string;
  totalDuplicates: string;
  totalTrimmedMessages: string;
  pendingMessages: string;
}
