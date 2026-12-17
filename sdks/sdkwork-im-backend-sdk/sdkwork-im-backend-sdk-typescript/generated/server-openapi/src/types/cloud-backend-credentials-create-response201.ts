import type { CloudCredentialSecret } from './cloud-credential-secret';

export interface CloudBackendCredentialsCreateResponse201 {
  code: 0;
  data: unknown & { item: CloudCredentialSecret; };
  /** Server-owned request correlation id. */
  traceId: string;
}
