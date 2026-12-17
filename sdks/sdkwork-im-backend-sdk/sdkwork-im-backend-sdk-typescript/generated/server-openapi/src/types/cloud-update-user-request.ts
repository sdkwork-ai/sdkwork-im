export interface CloudUpdateUserRequest {
  nickname?: string;
  avatarUrl?: string;
  gender?: 'male' | 'female' | 'unknown';
  profile?: Record<string, unknown>;
  customFields?: Record<string, unknown>;
  tags?: string[];
  status?: 'active' | 'disabled' | 'deactivated';
}
