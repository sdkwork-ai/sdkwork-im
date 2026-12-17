import type { CloudCredential } from './cloud-credential';

export interface CloudCredentialSecret {
  credential: CloudCredential;
  secret: string;
}
