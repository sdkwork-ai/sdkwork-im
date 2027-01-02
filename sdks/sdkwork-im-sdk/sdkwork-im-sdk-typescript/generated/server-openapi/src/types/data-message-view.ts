import type { DataDeliveryClass } from './data-delivery-class';
import type { DataTransportProtocol } from './data-transport-protocol';

export interface DataMessageView {
  messageId: string;
  channelId: string;
  seq: string;
  senderPrincipalId: string;
  senderPrincipalKind: string;
  senderDeviceId?: string | null;
  clientMessageId?: string | null;
  deliveryClass: DataDeliveryClass;
  protocol: DataTransportProtocol;
  priority: number;
  contentType: string;
  /** Base64-encoded binary payload. */
  payload: string;
  payloadBytes: string;
  createdAtMs: string;
  expiresAtMs?: string | null;
  checksum: string;
}
