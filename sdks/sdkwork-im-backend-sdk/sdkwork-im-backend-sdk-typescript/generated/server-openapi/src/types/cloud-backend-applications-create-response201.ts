import type { CloudApplication } from './cloud-application';

export interface CloudBackendApplicationsCreateResponse201 {
  code: 0;
  data: unknown & { item: CloudApplication; };
  /** Server-owned request correlation id. */
  traceId: string;
}
