import type { CloudMember } from './cloud-member';

export interface CloudClientMembersUpdateResponse {
  code: 0;
  data: unknown & { item: CloudMember; };
  /** Server-owned request correlation id. */
  traceId: string;
}
