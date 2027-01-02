import type { DataChannelMode } from './data-channel-mode';
import type { DataDeliveryClass } from './data-delivery-class';
import type { DataTransportProtocol } from './data-transport-protocol';

export interface DataChannelView {
  channelId: string;
  tenantId: string;
  organizationId: string;
  name?: string | null;
  mode: DataChannelMode;
  deliveryClass: DataDeliveryClass;
  allowedProtocols: DataTransportProtocol[];
  maxMembers: number;
  maxPayloadBytes: string;
  ttlMs: string;
  maxRetainedMessages: number;
  createdBy: string;
  createdAtMs: string;
  updatedAtMs: string;
  metadata?: Record<string, string>;
}
