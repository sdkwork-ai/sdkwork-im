export interface CloudUpdateMemberRequest {
  role?: 'admin' | 'member';
  nickname?: string;
  mutedUntil?: string;
}
