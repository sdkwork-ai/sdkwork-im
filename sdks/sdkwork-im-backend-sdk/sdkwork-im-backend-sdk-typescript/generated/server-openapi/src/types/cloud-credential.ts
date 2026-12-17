export interface CloudCredential {
  credentialId: string;
  applicationId: string;
  environment: 'development' | 'test' | 'production';
  kind: 'client' | 'server';
  name: string;
  secretPrefix: string;
  scopes: string[];
  status: 'active' | 'revoked';
  createdBy: string;
  createdAt: string;
  lastUsedAt?: string | null;
  expiresAt?: string | null;
  revokedAt?: string | null;
}
