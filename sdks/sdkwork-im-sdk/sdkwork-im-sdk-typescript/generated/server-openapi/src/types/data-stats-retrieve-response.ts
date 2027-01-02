import type { DataTransferStatsView } from './data-transfer-stats-view';

export interface DataStatsRetrieveResponse {
  code: 0;
  data: unknown & { item: DataTransferStatsView; };
  /** Server-owned request correlation id. */
  traceId: string;
}
