import type { RoomView } from './room-view';

export interface RoomsListResponse {
  code: 0;
  data: unknown & { items: RoomView[]; pageInfo: { mode: 'cursor'; nextCursor?: string | null; hasMore: boolean; }; };
  /** Server-owned request correlation id. */
  traceId: string;
}
