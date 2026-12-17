export interface CloudConversation {
  conversationId: string;
  conversationType: 'direct' | 'group' | 'system';
  name: string;
  avatarUrl?: string | null;
  announcement: string;
  ownerUserId?: string | null;
  memberCount: string;
  maxMembers: string;
  status: 'active' | 'dissolved';
  peerUserId?: string | null;
  lastMessageId?: string | null;
  lastMessageSeq: string;
  lastMessageAt?: string | null;
  lastMessageSummary?: string | null;
  unreadCount: string;
  pinned: boolean;
  muted: boolean;
  createdAt: string;
  updatedAt: string;
}
