import type { CloudUser } from './cloud-user';

export interface CloudClientMeRetrieveResponse {
  code: 0;
  data: unknown & { item: CloudUser; };
  /** Server-owned request correlation id. */
  traceId: string;
}
