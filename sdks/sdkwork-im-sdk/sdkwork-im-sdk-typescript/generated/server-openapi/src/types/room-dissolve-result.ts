export interface RoomDissolveResult {
  roomId: string;
  conversationId: string;
  accepted: true;
  status: 'dissolved';
  eventId: string;
  archivedAt: string;
}
