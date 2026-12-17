import type { CloudDevice } from './cloud-device';
import type { PageInfo } from './page-info';

export interface CloudClientMeDevicesListResponse {
  code: 0;
  data: unknown & { items: CloudDevice[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
