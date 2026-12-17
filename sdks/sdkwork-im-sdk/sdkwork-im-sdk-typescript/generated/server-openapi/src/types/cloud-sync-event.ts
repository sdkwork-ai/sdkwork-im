export interface CloudSyncEvent {
  eventSeq: string;
  eventType: string;
  conversationId?: string | null;
  messageId?: string | null;
  payload: Record<string, unknown>;
  createdAt: string;
}
