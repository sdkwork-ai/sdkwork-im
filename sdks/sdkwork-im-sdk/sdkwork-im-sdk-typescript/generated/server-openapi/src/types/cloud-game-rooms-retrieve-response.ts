import type { CloudGameRoom } from './cloud-game-room';

export interface CloudGameRoomsRetrieveResponse {
  code: 0;
  data: unknown & { item: CloudGameRoom; };
  /** Server-owned request correlation id. */
  traceId: string;
}
