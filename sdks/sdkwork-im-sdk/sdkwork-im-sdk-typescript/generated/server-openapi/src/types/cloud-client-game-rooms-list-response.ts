import type { CloudGameRoom } from './cloud-game-room';
import type { PageInfo } from './page-info';

export interface CloudClientGameRoomsListResponse {
  code: 0;
  data: unknown & { items: CloudGameRoom[]; pageInfo: PageInfo; };
  /** Server-owned request correlation id. */
  traceId: string;
}
