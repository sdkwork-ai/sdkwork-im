export interface CloudCreateGroupConversationRequest {
  name: string;
  memberUserIds: string[];
  maxMembers?: string;
  avatarUrl?: string;
  ownerUserId?: string;
}
