import type { CloudMember } from './cloud-member';
import type { PageInfo } from './page-info';

export interface CloudClientMembersListResponse {
  code: 0;
  data: unknown & { items: CloudMember[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
