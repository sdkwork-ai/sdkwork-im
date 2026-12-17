import type { CloudConversation } from './cloud-conversation';

export interface CloudClientMembersCreateResponse201 {
  code: 0;
  data: unknown & { item: CloudConversation; };
  /** Server-owned request correlation id. */
  traceId: string;
}
