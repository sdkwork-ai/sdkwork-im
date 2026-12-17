import type { CloudConversationPreferences } from './cloud-conversation-preferences';

export interface CloudClientConversationsPreferencesUpdateResponse {
  code: 0;
  data: unknown & { item: CloudConversationPreferences; };
  /** Server-owned request correlation id. */
  traceId: string;
}
