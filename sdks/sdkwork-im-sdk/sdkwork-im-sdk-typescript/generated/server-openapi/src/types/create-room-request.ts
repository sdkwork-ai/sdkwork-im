export interface CreateRoomRequest {
  /** Optional canonical room conversation id; when omitted the server derives one. */
  conversationId?: string;
  roomId: string;
  roomKind: 'live' | 'chat' | 'game';
  /** Optional capacity override bounded by the room kind default (game 8, chat 1000, live 10000). */
  maxMembers?: number;
}
