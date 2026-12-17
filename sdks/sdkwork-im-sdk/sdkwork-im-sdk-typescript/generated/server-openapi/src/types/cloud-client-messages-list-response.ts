import type { CloudMessage } from './cloud-message';
import type { PageInfo } from './page-info';

export interface CloudClientMessagesListResponse {
  code: 0;
  data: unknown & { items: CloudMessage[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
