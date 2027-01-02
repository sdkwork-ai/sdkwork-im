export interface CloudCreateGameRoomRequest {
  gameId: string;
  name: string;
  ownerUserId: string;
  memberUserIds?: string[];
  maxMembers?: string;
  metadata?: Record<string, unknown>;
}
