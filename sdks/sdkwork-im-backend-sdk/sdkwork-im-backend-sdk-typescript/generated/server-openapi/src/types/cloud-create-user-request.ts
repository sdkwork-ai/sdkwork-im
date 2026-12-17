export interface CloudCreateUserRequest {
  userId: string;
  nickname?: string;
  avatarUrl?: string;
  gender?: 'male' | 'female' | 'unknown';
  profile?: Record<string, unknown>;
  customFields?: Record<string, unknown>;
  tags?: string[];
  platformUserId?: string;
}
