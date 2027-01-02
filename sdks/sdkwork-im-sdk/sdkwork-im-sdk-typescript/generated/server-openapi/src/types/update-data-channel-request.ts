import type { DataDeliveryClass } from './data-delivery-class';
import type { DataTransportProtocol } from './data-transport-protocol';

export interface UpdateDataChannelRequest {
  name?: string;
  deliveryClass?: DataDeliveryClass;
  allowedProtocols?: DataTransportProtocol[];
  ttlMs?: string;
  maxRetainedMessages?: number;
  metadata?: Record<string, string>;
}
