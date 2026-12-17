import type { CloudEnvironment } from './cloud-environment';
import type { PageInfo } from './page-info';

export interface CloudBackendEnvironmentsListResponse {
  code: 0;
  data: unknown & { items: CloudEnvironment[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
