import type { DataMemberRole } from './data-member-role';

export interface AddDataMemberRequest {
  principalId: string;
  principalKind?: string;
  role?: DataMemberRole;
}
