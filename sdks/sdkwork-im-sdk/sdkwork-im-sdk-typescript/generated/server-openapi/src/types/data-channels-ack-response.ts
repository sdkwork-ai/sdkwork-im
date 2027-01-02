import type { DataAckView } from './data-ack-view';

export interface DataChannelsAckResponse {
  code: 0;
  data: unknown & { item: DataAckView; };
  /** Server-owned request correlation id. */
  traceId: string;
}
