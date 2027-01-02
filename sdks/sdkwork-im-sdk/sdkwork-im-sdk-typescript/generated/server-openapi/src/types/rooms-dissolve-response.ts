import type { RoomDissolveResult } from './room-dissolve-result';

export interface RoomsDissolveResponse {
  code: 0;
  data: unknown & { item: RoomDissolveResult; };
  /** Server-owned request correlation id. */
  traceId: string;
}
