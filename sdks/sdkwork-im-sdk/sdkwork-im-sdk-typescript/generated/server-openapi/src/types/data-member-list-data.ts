import type { DataMemberView } from './data-member-view';
import type { DataPageInfo } from './data-page-info';

export interface DataMemberListData {
  items: DataMemberView[];
  pageInfo: DataPageInfo;
}
