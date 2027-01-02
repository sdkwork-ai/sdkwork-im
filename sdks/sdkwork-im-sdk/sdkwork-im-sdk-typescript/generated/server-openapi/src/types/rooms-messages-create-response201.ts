import type { PostMessageResult } from './post-message-result';

export interface RoomsMessagesCreateResponse201 {
  code: 0;
  data: unknown & { item: PostMessageResult; };
  /** Server-owned request correlation id. */
  traceId: string;
}
