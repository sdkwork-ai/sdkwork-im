export interface CloudUser {
  userId: string;
  nickname: string;
  avatarUrl?: string | null;
  gender: string;
  profile: Record<string, unknown>;
  customFields: Record<string, unknown>;
  tags: string[];
  status: 'active' | 'disabled' | 'deactivated';
  platformUserId?: string | null;
  createdAt: string;
  updatedAt: string;
  lastActiveAt?: string | null;
  deactivatedAt?: string | null;
}
