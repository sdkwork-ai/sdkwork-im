import type { CloudApplication } from './cloud-application';
import type { PageInfo } from './page-info';

export interface CloudBackendApplicationsListResponse {
  code: 0;
  data: unknown & { items: CloudApplication[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
