export interface CloudMessage {
  conversationId: string;
  messageId: string;
  messageSeq: string;
  senderKind: 'user' | 'system';
  senderUserId: string;
  clientMsgId?: string | null;
  messageType: string;
  payload: Record<string, unknown>;
  replyToMessageId?: string | null;
  status: 'accepted' | 'edited' | 'recalled' | 'deleted';
  createdAt: string;
  updatedAt: string;
  editedAt?: string | null;
  recalledAt?: string | null;
}
