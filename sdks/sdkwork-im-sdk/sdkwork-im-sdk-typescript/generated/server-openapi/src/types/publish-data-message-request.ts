import type { DataDeliveryClass } from './data-delivery-class';
import type { DataTransportProtocol } from './data-transport-protocol';

export interface PublishDataMessageRequest {
  clientMessageId?: string;
  deliveryClass?: DataDeliveryClass;
  protocol?: DataTransportProtocol;
  priority?: number;
  contentType?: string;
  /** Base64-encoded binary payload. */
  payload: string;
  ttlMs?: string;
  excludeDeviceId?: string;
}
