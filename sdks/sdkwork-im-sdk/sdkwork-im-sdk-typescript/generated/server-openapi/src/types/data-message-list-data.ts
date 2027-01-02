import type { DataMessageView } from './data-message-view';
import type { DataPageInfo } from './data-page-info';

export interface DataMessageListData {
  channelId: string;
  items: DataMessageView[];
  pageInfo: DataPageInfo;
  trimmedThroughSeq: string;
  ackedSeq: string;
}
