export interface CloudGameRoom {
  roomId: string;
  conversationId: string;
  gameId: string;
  name: string;
  ownerUserId?: string | null;
  status: 'active' | 'dissolved';
  memberCount: string;
  maxMembers: string;
  metadata: Record<string, unknown>;
  createdAt: string;
  updatedAt: string;
  dissolvedAt?: string | null;
}
