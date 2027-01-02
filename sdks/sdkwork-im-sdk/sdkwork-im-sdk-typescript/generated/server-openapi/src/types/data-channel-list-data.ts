import type { DataChannelView } from './data-channel-view';
import type { DataPageInfo } from './data-page-info';

export interface DataChannelListData {
  items: DataChannelView[];
  pageInfo: DataPageInfo;
}
