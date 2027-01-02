import type { CloudGameRoom } from './cloud-game-room';

export interface CloudClientGameRoomsLeaveResponse {
  code: 0;
  data: unknown & { item: CloudGameRoom; };
  /** Server-owned request correlation id. */
  traceId: string;
}
