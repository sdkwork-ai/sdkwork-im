import type { DataMemberView } from './data-member-view';

export interface DataChannelsMembersCreateResponse201 {
  code: 0;
  data: unknown & { item: DataMemberView; };
  /** Server-owned request correlation id. */
  traceId: string;
}
