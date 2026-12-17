import type { CloudSyncEvent } from './cloud-sync-event';
import type { PageInfo } from './page-info';

export interface CloudClientSyncListResponse {
  code: 0;
  data: unknown & { items: CloudSyncEvent[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
