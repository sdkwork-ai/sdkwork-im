import type { DataMessageView } from './data-message-view';

export interface DataPublishResultView {
  duplicate: boolean;
  deliveredLinks: string;
  droppedLinks: string;
  message: DataMessageView;
}
