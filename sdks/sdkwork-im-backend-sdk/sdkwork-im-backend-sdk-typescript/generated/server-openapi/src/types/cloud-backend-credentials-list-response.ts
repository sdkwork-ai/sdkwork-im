import type { CloudCredential } from './cloud-credential';
import type { PageInfo } from './page-info';

export interface CloudBackendCredentialsListResponse {
  code: 0;
  data: unknown & { items: CloudCredential[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
