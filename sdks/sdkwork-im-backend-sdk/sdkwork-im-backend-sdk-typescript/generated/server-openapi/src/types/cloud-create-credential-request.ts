export interface CloudCreateCredentialRequest {
  kind: 'client' | 'server';
  name?: string;
  scopes?: string[];
  expiresAt?: string;
}
