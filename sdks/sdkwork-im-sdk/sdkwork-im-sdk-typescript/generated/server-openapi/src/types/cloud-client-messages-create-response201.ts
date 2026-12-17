import type { CloudMessage } from './cloud-message';

export interface CloudClientMessagesCreateResponse201 {
  code: 0;
  data: unknown & { item: CloudMessage; };
  /** Server-owned request correlation id. */
  traceId: string;
}
