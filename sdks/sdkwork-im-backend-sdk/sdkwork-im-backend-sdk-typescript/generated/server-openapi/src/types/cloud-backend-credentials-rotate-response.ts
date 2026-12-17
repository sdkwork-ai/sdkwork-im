import type { CloudCredentialRotation } from './cloud-credential-rotation';

export interface CloudBackendCredentialsRotateResponse {
  code: 0;
  data: unknown & CloudCredentialRotation;
  /** Server-owned request correlation id. */
  traceId: string;
}
