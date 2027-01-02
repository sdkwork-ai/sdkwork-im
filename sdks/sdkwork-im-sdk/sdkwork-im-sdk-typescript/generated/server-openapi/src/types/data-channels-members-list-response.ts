import type { DataMemberListData } from './data-member-list-data';

export interface DataChannelsMembersListResponse {
  code: 0;
  data: unknown & DataMemberListData;
  /** Server-owned request correlation id. */
  traceId: string;
}
