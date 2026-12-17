import type { CloudUser } from './cloud-user';
import type { PageInfo } from './page-info';

export interface CloudBackendUsersListResponse {
  code: 0;
  data: unknown & { items: CloudUser[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
