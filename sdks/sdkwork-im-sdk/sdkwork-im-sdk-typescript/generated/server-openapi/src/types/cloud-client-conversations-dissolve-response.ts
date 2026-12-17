export interface CloudClientConversationsDissolveResponse {
  code: 0;
  data: unknown & { accepted: true; resourceId?: string; status?: string; };
  /** Server-owned request correlation id. */
  traceId: string;
}
