import type { CloudMessage } from './cloud-message';

export interface CloudClientMessagesUpdateResponse {
  code: 0;
  data: unknown & { item: CloudMessage; };
  /** Server-owned request correlation id. */
  traceId: string;
}
