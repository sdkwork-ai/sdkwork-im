import type { CloudCredential } from './cloud-credential';

export interface CloudCredentialRotation {
  accepted: true;
  resourceId?: string;
  status?: string;
  credential: CloudCredential;
  secret: string;
}
