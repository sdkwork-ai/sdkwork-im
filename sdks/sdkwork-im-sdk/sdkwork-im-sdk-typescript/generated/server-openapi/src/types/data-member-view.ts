import type { DataMemberRole } from './data-member-role';

export interface DataMemberView {
  channelId: string;
  principalId: string;
  principalKind: string;
  role: DataMemberRole;
  joinedAtMs: string;
}
