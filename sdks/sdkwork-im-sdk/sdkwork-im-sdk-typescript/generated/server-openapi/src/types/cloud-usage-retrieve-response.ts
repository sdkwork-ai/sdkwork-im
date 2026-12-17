import type { CloudUsageSummary } from './cloud-usage-summary';

export interface CloudUsageRetrieveResponse {
  code: 0;
  data: unknown & { item: CloudUsageSummary; };
  /** Server-owned request correlation id. */
  traceId: string;
}
