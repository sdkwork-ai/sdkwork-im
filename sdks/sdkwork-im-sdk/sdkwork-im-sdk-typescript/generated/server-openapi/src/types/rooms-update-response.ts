import type { RoomView } from './room-view';

export interface RoomsUpdateResponse {
  code: 0;
  data: unknown & { item: RoomView; };
  /** Server-owned request correlation id. */
  traceId: string;
}
