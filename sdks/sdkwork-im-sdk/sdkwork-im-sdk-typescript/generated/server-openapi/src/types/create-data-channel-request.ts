import type { DataChannelMode } from './data-channel-mode';
import type { DataDeliveryClass } from './data-delivery-class';
import type { DataTransportProtocol } from './data-transport-protocol';

export interface CreateDataChannelRequest {
  name?: string;
  mode?: DataChannelMode;
  deliveryClass?: DataDeliveryClass;
  allowedProtocols?: DataTransportProtocol[];
  directPeerPrincipalId?: string;
  directPeerPrincipalKind?: string;
  maxMembers?: number;
  maxPayloadBytes?: string;
  ttlMs?: string;
  maxRetainedMessages?: number;
  metadata?: Record<string, string>;
}
