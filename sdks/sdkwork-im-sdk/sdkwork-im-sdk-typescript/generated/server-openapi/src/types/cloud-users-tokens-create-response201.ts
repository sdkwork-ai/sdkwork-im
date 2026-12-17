import type { CloudToken } from './cloud-token';

export interface CloudUsersTokensCreateResponse201 {
  code: 0;
  data: unknown & { item: CloudToken; };
  /** Server-owned request correlation id. */
  traceId: string;
}
