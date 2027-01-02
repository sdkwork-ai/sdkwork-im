import type { DataChannelListData } from './data-channel-list-data';

export interface DataChannelsListResponse {
  code: 0;
  data: unknown & DataChannelListData;
  /** Server-owned request correlation id. */
  traceId: string;
}
