import type { DataMessageListData } from './data-message-list-data';

export interface DataChannelsMessagesListResponse {
  code: 0;
  data: unknown & DataMessageListData;
  /** Server-owned request correlation id. */
  traceId: string;
}
