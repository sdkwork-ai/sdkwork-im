import type { CloudConversation } from './cloud-conversation';
import type { PageInfo } from './page-info';

export interface CloudClientConversationsListResponse {
  code: 0;
  data: unknown & { items: CloudConversation[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
