export interface CloudSendMessageRequest {
  messageType: string;
  payload?: Record<string, unknown>;
  clientMsgId?: string;
  replyToMessageId?: string;
  senderUserId?: string;
  conversationId?: string;
}
