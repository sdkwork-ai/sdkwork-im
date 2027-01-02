import {
  createImGameDataChannelBody,
  createImGameDataEnvelope,
  type ImDataGameProfile,
} from './data-scenarios.js';
import type {
  AckDataMessagesRequest,
  AddDataMemberRequest,
  CreateDataChannelRequest,
  DataAckView,
  DataChannelListData,
  DataChannelMode,
  DataChannelView,
  DataDeliveryClass,
  DataMemberListData,
  DataMemberView,
  DataMessageListData,
  DataPublishResultView,
  DataTransferStatsView,
  DataTransportProtocol,
  PublishDataMessageRequest,
  UpdateDataChannelRequest,
} from '../generated/server-openapi/dist/index.js';

export type {
  AckDataMessagesRequest,
  AddDataMemberRequest,
  CreateDataChannelRequest,
  DataAckView,
  DataChannelListData,
  DataChannelMode,
  DataChannelView,
  DataDeliveryClass,
  DataMemberListData,
  DataMemberView,
  DataMessageListData,
  DataPublishResultView,
  DataTransferStatsView,
  DataTransportProtocol,
  PublishDataMessageRequest,
  UpdateDataChannelRequest,
} from '../generated/server-openapi/dist/index.js';

interface DataChannelsApiPort {
  list(params?: { pageSize?: number; cursor?: string }): Promise<DataChannelListData>;
  create(body: CreateDataChannelRequest): Promise<DataChannelView>;
  retrieve(channelId: string): Promise<DataChannelView>;
  update(channelId: string, body: UpdateDataChannelRequest): Promise<DataChannelView>;
  delete(channelId: string): Promise<void>;
  ack(channelId: string, body: AckDataMessagesRequest): Promise<DataAckView>;
  members: {
    list(
      channelId: string,
      params?: { pageSize?: number; cursor?: string },
    ): Promise<DataMemberListData>;
    create(channelId: string, body: AddDataMemberRequest): Promise<DataMemberView>;
    delete(channelId: string, principalId: string): Promise<void>;
  };
  messages: {
    list(
      channelId: string,
      params?: { pageSize?: number; cursor?: string },
    ): Promise<DataMessageListData>;
    create(channelId: string, body: PublishDataMessageRequest): Promise<DataPublishResultView>;
  };
}

export interface ImDataApiPort {
  channels: DataChannelsApiPort;
  stats: {
    retrieve(): Promise<DataTransferStatsView>;
  };
}

export function encodeDataPayload(payload: Uint8Array | string): string {
  const bytes = typeof payload === 'string' ? new TextEncoder().encode(payload) : payload;
  if (typeof globalThis.btoa === 'function') {
    let binary = '';
    for (const byte of bytes) {
      binary += String.fromCharCode(byte);
    }
    return globalThis.btoa(binary);
  }
  const buffer = (globalThis as { Buffer?: { from(value: Uint8Array): { toString(encoding: string): string } } }).Buffer;
  if (buffer) {
    return buffer.from(bytes).toString('base64');
  }
  throw new Error('No base64 encoder is available in this runtime.');
}

export function decodeDataPayload(payloadBase64: string): Uint8Array {
  if (typeof globalThis.atob === 'function') {
    const binary = globalThis.atob(payloadBase64);
    const bytes = new Uint8Array(binary.length);
    for (let index = 0; index < binary.length; index += 1) {
      bytes[index] = binary.charCodeAt(index);
    }
    return bytes;
  }
  const buffer = (globalThis as { Buffer?: { from(value: string, encoding: string): Uint8Array } }).Buffer;
  if (buffer) {
    return new Uint8Array(buffer.from(payloadBase64, 'base64'));
  }
  throw new Error('No base64 decoder is available in this runtime.');
}

function stringifyInt64(value: string | number | bigint): string {
  if (typeof value === 'bigint') {
    return value.toString();
  }
  if (typeof value === 'number') {
    if (!Number.isSafeInteger(value) || value < 0) {
      throw new Error('int64 value must be a non-negative safe integer or decimal string.');
    }
    return String(value);
  }
  if (!/^[0-9]+$/u.test(value)) {
    throw new Error('int64 value must be a decimal string.');
  }
  return value;
}

export interface ImCreateDirectChannelOptions {
  deliveryClass?: DataDeliveryClass;
  allowedProtocols?: DataTransportProtocol[];
  ttlMs?: string | number | bigint;
  maxMembers?: number;
  maxPayloadBytes?: string | number | bigint;
  maxRetainedMessages?: number;
  metadata?: Record<string, string>;
}

export interface ImPublishBytesOptions {
  clientMessageId?: string;
  deliveryClass?: DataDeliveryClass;
  protocol?: DataTransportProtocol;
  priority?: number;
  contentType?: string;
  ttlMs?: string | number | bigint;
  excludeDeviceId?: string;
}

export class ImDataModule {
  constructor(private readonly api: ImDataApiPort) {}

  listChannels(params?: { pageSize?: number; cursor?: string }): Promise<DataChannelListData> {
    return this.api.channels.list(params);
  }

  createChannel(body: CreateDataChannelRequest): Promise<DataChannelView> {
    return this.api.channels.create(body);
  }

  /**
   * Creates a channel from a game-defined transfer profile. The profile maps
   * the game's scenario/schema/custom policy onto the same generic channel
   * API and metadata contract used by every SDK language.
   */
  createGameChannel(profile: ImDataGameProfile): Promise<DataChannelView> {
    return this.createChannel(createImGameDataChannelBody(profile));
  }

  createDirectChannel(
    peerPrincipalId: string,
    options: ImCreateDirectChannelOptions = {},
  ): Promise<DataChannelView> {
    const body: CreateDataChannelRequest = {
      mode: 'direct',
      directPeerPrincipalId: peerPrincipalId,
      ...(options.deliveryClass ? { deliveryClass: options.deliveryClass } : {}),
      ...(options.allowedProtocols ? { allowedProtocols: [...options.allowedProtocols] } : {}),
      ...(options.ttlMs !== undefined ? { ttlMs: stringifyInt64(options.ttlMs) } : {}),
      ...(options.maxMembers !== undefined ? { maxMembers: options.maxMembers } : {}),
      ...(options.maxPayloadBytes !== undefined
        ? { maxPayloadBytes: stringifyInt64(options.maxPayloadBytes) }
        : {}),
      ...(options.maxRetainedMessages !== undefined
        ? { maxRetainedMessages: options.maxRetainedMessages }
        : {}),
      ...(options.metadata ? { metadata: { ...options.metadata } } : {}),
    };
    return this.api.channels.create(body);
  }

  createGroupChannel(
    name: string,
    options: ImCreateDirectChannelOptions = {},
  ): Promise<DataChannelView> {
    const body: CreateDataChannelRequest = {
      name,
      mode: 'group',
      ...(options.deliveryClass ? { deliveryClass: options.deliveryClass } : {}),
      ...(options.allowedProtocols ? { allowedProtocols: [...options.allowedProtocols] } : {}),
      ...(options.ttlMs !== undefined ? { ttlMs: stringifyInt64(options.ttlMs) } : {}),
      ...(options.maxMembers !== undefined ? { maxMembers: options.maxMembers } : {}),
      ...(options.maxPayloadBytes !== undefined
        ? { maxPayloadBytes: stringifyInt64(options.maxPayloadBytes) }
        : {}),
      ...(options.maxRetainedMessages !== undefined
        ? { maxRetainedMessages: options.maxRetainedMessages }
        : {}),
      ...(options.metadata ? { metadata: { ...options.metadata } } : {}),
    };
    return this.api.channels.create(body);
  }

  createBroadcastChannel(
    name: string,
    options: ImCreateDirectChannelOptions = {},
  ): Promise<DataChannelView> {
    const body: CreateDataChannelRequest = {
      name,
      mode: 'broadcast',
      ...(options.deliveryClass ? { deliveryClass: options.deliveryClass } : {}),
      ...(options.allowedProtocols ? { allowedProtocols: [...options.allowedProtocols] } : {}),
      ...(options.ttlMs !== undefined ? { ttlMs: stringifyInt64(options.ttlMs) } : {}),
      ...(options.maxMembers !== undefined ? { maxMembers: options.maxMembers } : {}),
      ...(options.maxPayloadBytes !== undefined
        ? { maxPayloadBytes: stringifyInt64(options.maxPayloadBytes) }
        : {}),
      ...(options.maxRetainedMessages !== undefined
        ? { maxRetainedMessages: options.maxRetainedMessages }
        : {}),
      ...(options.metadata ? { metadata: { ...options.metadata } } : {}),
    };
    return this.api.channels.create(body);
  }

  getChannel(channelId: string): Promise<DataChannelView> {
    return this.api.channels.retrieve(channelId);
  }

  updateChannel(channelId: string, body: UpdateDataChannelRequest): Promise<DataChannelView> {
    return this.api.channels.update(channelId, body);
  }

  deleteChannel(channelId: string): Promise<void> {
    return this.api.channels.delete(channelId);
  }

  listMembers(
    channelId: string,
    params?: { pageSize?: number; cursor?: string },
  ): Promise<DataMemberListData> {
    return this.api.channels.members.list(channelId, params);
  }

  addMember(channelId: string, body: AddDataMemberRequest): Promise<DataMemberView> {
    return this.api.channels.members.create(channelId, body);
  }

  joinBroadcastChannel(channelId: string, principalId: string): Promise<DataMemberView> {
    return this.api.channels.members.create(channelId, {
      principalId,
      role: 'subscriber',
    });
  }

  removeMember(channelId: string, principalId: string): Promise<void> {
    return this.api.channels.members.delete(channelId, principalId);
  }

  publish(channelId: string, body: PublishDataMessageRequest): Promise<DataPublishResultView> {
    const normalized: PublishDataMessageRequest = {
      ...body,
      ...(body.ttlMs !== undefined ? { ttlMs: stringifyInt64(body.ttlMs) } : {}),
    };
    return this.api.channels.messages.create(channelId, normalized);
  }

  publishBytes(
    channelId: string,
    payload: Uint8Array | string,
    options: ImPublishBytesOptions = {},
  ): Promise<DataPublishResultView> {
    const body: PublishDataMessageRequest = {
      payload: encodeDataPayload(payload),
      ...(options.clientMessageId ? { clientMessageId: options.clientMessageId } : {}),
      ...(options.deliveryClass ? { deliveryClass: options.deliveryClass } : {}),
      ...(options.protocol ? { protocol: options.protocol } : {}),
      ...(options.priority !== undefined ? { priority: options.priority } : {}),
      ...(options.contentType ? { contentType: options.contentType } : {}),
      ...(options.ttlMs !== undefined ? { ttlMs: stringifyInt64(options.ttlMs) } : {}),
      ...(options.excludeDeviceId ? { excludeDeviceId: options.excludeDeviceId } : {}),
    };
    return this.api.channels.messages.create(channelId, body);
  }

  publishJson(
    channelId: string,
    value: unknown,
    options: ImPublishBytesOptions = {},
  ): Promise<DataPublishResultView> {
    return this.publishBytes(channelId, JSON.stringify(value), {
      ...options,
      contentType: options.contentType ?? 'application/json',
    });
  }

  /**
   * Publishes a game payload wrapped in the uniform game data envelope
   * (`schema`, `schemaVersion`, `gameKey`, `sentAtMs`, `payload`).
   */
  publishGameJson(
    channelId: string,
    profile: ImDataGameProfile,
    payload: unknown,
    options: ImPublishBytesOptions = {},
  ): Promise<DataPublishResultView> {
    return this.publishJson(
      channelId,
      createImGameDataEnvelope(profile, payload),
      options,
    );
  }

  listMessages(
    channelId: string,
    params?: { pageSize?: number; cursor?: string },
  ): Promise<DataMessageListData> {
    return this.api.channels.messages.list(channelId, params);
  }

  ack(channelId: string, ackedSeq: string | number | bigint): Promise<DataAckView> {
    return this.api.channels.ack(channelId, { ackedSeq: stringifyInt64(ackedSeq) });
  }

  stats(): Promise<DataTransferStatsView> {
    return this.api.stats.retrieve();
  }
}
