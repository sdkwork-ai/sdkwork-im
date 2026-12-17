export interface CloudDevice {
  deviceId: string;
  userId: string;
  deviceName: string;
  deviceType: string;
  osVersion: string;
  clientVersion: string;
  status: 'active' | 'revoked';
  createdAt: string;
  lastActiveAt: string;
  revokedAt?: string | null;
}
