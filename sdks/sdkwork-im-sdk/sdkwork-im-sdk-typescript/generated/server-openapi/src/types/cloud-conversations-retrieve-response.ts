import type { CloudConversation } from './cloud-conversation';

export interface CloudConversationsRetrieveResponse {
  code: 0;
  data: unknown & { item: CloudConversation; };
  /** Server-owned request correlation id. */
  traceId: string;
}
