export interface CloudMember {
  conversationId: string;
  userId: string;
  role: 'owner' | 'admin' | 'member';
  state: 'joined' | 'invited' | 'left' | 'removed' | 'banned';
  nickname?: string | null;
  mutedUntil?: string | null;
  joinedAt?: string | null;
}
