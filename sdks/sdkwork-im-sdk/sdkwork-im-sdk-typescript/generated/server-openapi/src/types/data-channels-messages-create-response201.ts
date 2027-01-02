import type { DataPublishResultView } from './data-publish-result-view';

export interface DataChannelsMessagesCreateResponse201 {
  code: 0;
  data: unknown & { item: DataPublishResultView; };
  /** Server-owned request correlation id. */
  traceId: string;
}
