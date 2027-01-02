import type { DataChannelView } from './data-channel-view';

export interface DataChannelsRetrieveResponse {
  code: 0;
  data: unknown & { item: DataChannelView; };
  /** Server-owned request correlation id. */
  traceId: string;
}
