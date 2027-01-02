import {
  decodeDataPayload,
  encodeDataPayload,
} from './data-module.js';

export type ImDataDeliveryClass = 'realtime' | 'standard' | 'bulk';
export type ImDataTransportProtocol = 'udp' | 'tcp' | 'quic' | 'websocket' | 'http';

export interface ImDataMessage {
  messageId: string;
  channelId: string;
  seq: string;
  senderPrincipalId: string;
  senderPrincipalKind: string;
  senderDeviceId?: string | null;
  clientMessageId?: string | null;
  deliveryClass: ImDataDeliveryClass;
  protocol: ImDataTransportProtocol;
  priority: number;
  contentType: string;
  payload: string;
  payloadBytes: string;
  createdAtMs: string;
  expiresAtMs?: string | null;
  checksum: string;
}

export interface ImDataFrameEvent {
  channelId: string;
  channelMode?: string;
  message: ImDataMessage;
  receivedAt: string;
}

export interface ImDataPublishedEvent {
  duplicate: boolean;
  deliveredLinks: string;
  droppedLinks: string;
  payloadOmitted?: boolean;
  message: ImDataMessage;
}

export interface ImDataWindowEvent {
  channelId: string;
  items: ImDataMessage[];
  nextAfterSeq: string;
  hasMore: boolean;
  trimmedThroughSeq: string;
  ackedSeq: string;
}

export interface ImDataAckEvent {
  channelId: string;
  ackedSeq: string;
  trimmedThroughSeq: string;
}

export interface ImDataSubscribedEvent {
  channels: Array<{
    channelId: string;
    mode: string;
    deliveryClass: ImDataDeliveryClass;
    allowedProtocols: ImDataTransportProtocol[];
    latestSeq: string;
    ackedSeq: string;
    pendingCount: string;
  }>;
}

export interface ImDataErrorEvent {
  code: string;
  message: string;
  retryAfterMs?: string;
}

export interface ImDataPublishOptions {
  clientMessageId?: string;
  deliveryClass?: ImDataDeliveryClass;
  protocol?: ImDataTransportProtocol;
  priority?: number;
  contentType?: string;
  ttlMs?: string | number | bigint;
  excludeDeviceId?: string;
}

export interface ImDataStreamController extends ImDataStream {
  markReady(): void;
  handleInboundFrame(frame: Record<string, unknown>): boolean;
}

export interface ImDataStream {
  subscribe(channelIds: string[]): void;
  publish(
    channelId: string,
    payload: Uint8Array | string,
    options?: ImDataPublishOptions,
  ): string;
  publishJson(
    channelId: string,
    value: unknown,
    options?: ImDataPublishOptions,
  ): string;
  pull(channelId: string, afterSeq?: string | number | bigint, limit?: number): void;
  ack(channelId: string, ackedSeq: string | number | bigint): void;
  onFrame(handler: (event: ImDataFrameEvent) => void): () => void;
  onPublished(handler: (event: ImDataPublishedEvent) => void): () => void;
  onWindow(handler: (event: ImDataWindowEvent) => void): () => void;
  onAcked(handler: (event: ImDataAckEvent) => void): () => void;
  onSubscribed(handler: (event: ImDataSubscribedEvent) => void): () => void;
  onError(handler: (event: ImDataErrorEvent) => void): () => void;
}

const DATA_SUBSCRIBE_SCHEMA = 'cc.data.subscribe.v1';
const DATA_PUBLISH_SCHEMA = 'cc.data.publish.v1';
const DATA_PUBLISH_CHUNK_SCHEMA = 'cc.data.publish.chunk.v1';
const DATA_PULL_SCHEMA = 'cc.data.pull.v1';
const DATA_ACK_SCHEMA = 'cc.data.ack.v1';
const MAX_PENDING_FRAGMENT_MESSAGES = 64;
const MAX_PENDING_FRAGMENT_BYTES = 16 * 1024 * 1024;
/** Raw payload size per chunk for chunked live stream publishes. */
export const IM_DATA_STREAM_PUBLISH_CHUNK_BYTES = 32 * 1024;
/** Maximum raw payload accepted by live stream publish; use HTTP above this. */
export const IM_DATA_STREAM_MAX_PUBLISH_BYTES = 8 * 1024 * 1024;

interface PendingFragments {
  fragmentCount: number;
  totalBytes: number;
  checksum: string;
  meta: Record<string, unknown>;
  chunks: Map<number, Uint8Array>;
  receivedBytes: number;
  createdAt: number;
}

interface DataStreamRuntimeOptions {
  send: (schema: string, kind: 'cmd' | 'ack', payload: Record<string, unknown>) => void;
  isReady: () => boolean;
  getUdpSessionToken: () => string | undefined;
  isUdpTransport: () => boolean;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function pickString(...values: unknown[]): string | undefined {
  for (const value of values) {
    if (typeof value === 'string' && value.trim().length > 0) {
      return value.trim();
    }
    if (typeof value === 'number' && Number.isFinite(value)) {
      return String(value);
    }
  }
  return undefined;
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

function fnv1a64(bytes: Uint8Array): bigint {
  const prime = 0x100000001b3n;
  const mask = 0xffffffffffffffffn;
  let hash = 0xcbf29ce484222325n;
  for (const byte of bytes) {
    hash ^= BigInt(byte);
    hash = (hash * prime) & mask;
  }
  return hash;
}

function parseMessageView(value: unknown): ImDataMessage | undefined {
  if (!isRecord(value)) {
    return undefined;
  }
  const messageId = pickString(value.messageId);
  const channelId = pickString(value.channelId);
  if (!messageId || !channelId) {
    return undefined;
  }
  const deliveryClass = pickString(value.deliveryClass);
  const protocol = pickString(value.protocol);
  return {
    messageId,
    channelId,
    seq: pickString(value.seq) ?? '0',
    senderPrincipalId: pickString(value.senderPrincipalId) ?? '',
    senderPrincipalKind: pickString(value.senderPrincipalKind) ?? 'user',
    senderDeviceId: typeof value.senderDeviceId === 'string' ? value.senderDeviceId : null,
    clientMessageId: typeof value.clientMessageId === 'string' ? value.clientMessageId : null,
    deliveryClass: (deliveryClass === 'standard' || deliveryClass === 'bulk'
      ? deliveryClass
      : 'realtime'),
    protocol: (protocol === 'tcp' || protocol === 'quic' || protocol === 'websocket' || protocol === 'http'
      ? protocol
      : 'udp'),
    priority: typeof value.priority === 'number' ? value.priority : 0,
    contentType: pickString(value.contentType) ?? 'application/octet-stream',
    payload: typeof value.payload === 'string' ? value.payload : '',
    payloadBytes: pickString(value.payloadBytes) ?? '0',
    createdAtMs: pickString(value.createdAtMs) ?? '0',
    expiresAtMs: pickString(value.expiresAtMs) ?? null,
    checksum: pickString(value.checksum) ?? '0',
  };
}

function parseMessageList(value: unknown): ImDataMessage[] {
  if (!Array.isArray(value)) {
    return [];
  }
  return value
    .map((item) => parseMessageView(item))
    .filter((item): item is ImDataMessage => item !== undefined);
}

class ImDataStreamImpl implements ImDataStream {
  private readonly frameHandlers = new Set<(event: ImDataFrameEvent) => void>();
  private readonly publishedHandlers = new Set<(event: ImDataPublishedEvent) => void>();
  private readonly windowHandlers = new Set<(event: ImDataWindowEvent) => void>();
  private readonly ackedHandlers = new Set<(event: ImDataAckEvent) => void>();
  private readonly subscribedHandlers = new Set<(event: ImDataSubscribedEvent) => void>();
  private readonly errorHandlers = new Set<(event: ImDataErrorEvent) => void>();
  private readonly fragments = new Map<string, PendingFragments>();
  private desiredChannels: string[] = [];
  private pendingSubscriptionFlush = false;
  private clientMessageCounter = 0;

  constructor(private readonly runtime: DataStreamRuntimeOptions) {}

  markReady(): void {
    if (this.desiredChannels.length > 0) {
      this.pendingSubscriptionFlush = true;
    }
    this.flushSubscriptions();
  }

  subscribe(channelIds: string[]): void {
    const normalized = [...new Set(channelIds.map((id) => id.trim()).filter(Boolean))];
    this.desiredChannels = normalized;
    this.pendingSubscriptionFlush = true;
    this.flushSubscriptions();
  }

  publish(
    channelId: string,
    payload: Uint8Array | string,
    options: ImDataPublishOptions = {},
  ): string {
    this.assertReady();
    const normalizedChannel = channelId.trim();
    if (!normalizedChannel) {
      throw new Error('channelId must not be empty.');
    }
    const bytes = typeof payload === 'string' ? new TextEncoder().encode(payload) : payload;
    if (bytes.length > IM_DATA_STREAM_MAX_PUBLISH_BYTES) {
      throw new Error(
        `data stream publish payload exceeds ${IM_DATA_STREAM_MAX_PUBLISH_BYTES} bytes; use the HTTP data module publishBytes for larger payloads.`,
      );
    }
    this.clientMessageCounter += 1;
    const clientMessageId = options.clientMessageId
      ?? `im-data-${Date.now()}-${this.clientMessageCounter}`;
    const publishOptions: Record<string, unknown> = {
      ...(options.deliveryClass ? { deliveryClass: options.deliveryClass } : {}),
      ...(options.protocol ? { protocol: options.protocol } : {}),
      ...(options.priority !== undefined ? { priority: options.priority } : {}),
      ...(options.contentType ? { contentType: options.contentType } : {}),
      ...(options.ttlMs !== undefined ? { ttlMs: stringifyInt64(options.ttlMs) } : {}),
      ...(options.excludeDeviceId ? { excludeDeviceId: options.excludeDeviceId } : {}),
      ...this.udpSessionTokenField(),
    };
    if (bytes.length <= IM_DATA_STREAM_PUBLISH_CHUNK_BYTES) {
      this.runtime.send(DATA_PUBLISH_SCHEMA, 'cmd', {
        type: 'data.publish',
        channelId: normalizedChannel,
        clientMessageId,
        payload: encodeDataPayload(bytes),
        ...publishOptions,
      });
      return clientMessageId;
    }
    const chunkCount = Math.ceil(bytes.length / IM_DATA_STREAM_PUBLISH_CHUNK_BYTES);
    const uploadId = `upl-${Date.now()}-${this.clientMessageCounter}`;
    const checksum = fnv1a64(bytes).toString();
    for (let chunkIndex = 0; chunkIndex < chunkCount; chunkIndex += 1) {
      const start = chunkIndex * IM_DATA_STREAM_PUBLISH_CHUNK_BYTES;
      const end = Math.min(start + IM_DATA_STREAM_PUBLISH_CHUNK_BYTES, bytes.length);
      this.runtime.send(DATA_PUBLISH_CHUNK_SCHEMA, 'cmd', {
        type: 'data.publish.chunk',
        uploadId,
        channelId: normalizedChannel,
        chunkIndex,
        chunkCount,
        totalBytes: String(bytes.length),
        checksum,
        clientMessageId,
        payload: encodeDataPayload(bytes.subarray(start, end)),
        ...publishOptions,
      });
    }
    return clientMessageId;
  }

  publishJson(
    channelId: string,
    value: unknown,
    options: ImDataPublishOptions = {},
  ): string {
    return this.publish(channelId, JSON.stringify(value), {
      ...options,
      contentType: options.contentType ?? 'application/json',
    });
  }

  pull(channelId: string, afterSeq?: string | number | bigint, limit?: number): void {
    this.assertReady();
    const body: Record<string, unknown> = {
      type: 'data.pull',
      channelId: channelId.trim(),
      ...(afterSeq !== undefined ? { afterSeq: stringifyInt64(afterSeq) } : {}),
      ...(limit !== undefined ? { limit } : {}),
      ...this.udpSessionTokenField(),
    };
    this.runtime.send(DATA_PULL_SCHEMA, 'cmd', body);
  }

  ack(channelId: string, ackedSeq: string | number | bigint): void {
    this.assertReady();
    const body: Record<string, unknown> = {
      type: 'data.ack',
      channelId: channelId.trim(),
      ackedSeq: stringifyInt64(ackedSeq),
      ...this.udpSessionTokenField(),
    };
    this.runtime.send(DATA_ACK_SCHEMA, 'ack', body);
  }

  onFrame(handler: (event: ImDataFrameEvent) => void): () => void {
    return this.subscribeHandler(this.frameHandlers, handler);
  }

  onPublished(handler: (event: ImDataPublishedEvent) => void): () => void {
    return this.subscribeHandler(this.publishedHandlers, handler);
  }

  onWindow(handler: (event: ImDataWindowEvent) => void): () => void {
    return this.subscribeHandler(this.windowHandlers, handler);
  }

  onAcked(handler: (event: ImDataAckEvent) => void): () => void {
    return this.subscribeHandler(this.ackedHandlers, handler);
  }

  onSubscribed(handler: (event: ImDataSubscribedEvent) => void): () => void {
    return this.subscribeHandler(this.subscribedHandlers, handler);
  }

  onError(handler: (event: ImDataErrorEvent) => void): () => void {
    return this.subscribeHandler(this.errorHandlers, handler);
  }

  /** Handles one unwrapped CCP business payload. Returns true when consumed. */
  handleInboundFrame(frame: Record<string, unknown>): boolean {
    const frameType = pickString(frame.type);
    if (!frameType) {
      return false;
    }
    if (frameType === 'error') {
      const code = pickString(frame.code) ?? '';
      if (!code.startsWith('data_')) {
        return false;
      }
      const event: ImDataErrorEvent = {
        code,
        message: pickString(frame.message) ?? 'data transfer error',
        ...(pickString(frame.retryAfterMs) ? { retryAfterMs: pickString(frame.retryAfterMs) } : {}),
      };
      for (const handler of this.errorHandlers) {
        handler(event);
      }
      return true;
    }
    switch (frameType) {
      case 'data.frame': {
        const message = parseMessageView(frame.frame);
        if (!message) {
          return true;
        }
        const event: ImDataFrameEvent = {
          channelId: message.channelId,
          ...(pickString(frame.channelMode) ? { channelMode: pickString(frame.channelMode) } : {}),
          message,
          receivedAt: new Date().toISOString(),
        };
        for (const handler of this.frameHandlers) {
          handler(event);
        }
        return true;
      }
      case 'data.fragment': {
        this.handleFragment(frame);
        return true;
      }
      case 'data.publish.chunk_ack': {
        return true;
      }
      case 'data.published': {
        const message = parseMessageView(frame.message);
        if (message) {
          const event: ImDataPublishedEvent = {
            duplicate: frame.duplicate === true,
            deliveredLinks: pickString(frame.deliveredLinks) ?? '0',
            droppedLinks: pickString(frame.droppedLinks) ?? '0',
            ...(frame.payloadOmitted === true ? { payloadOmitted: true } : {}),
            message,
          };
          for (const handler of this.publishedHandlers) {
            handler(event);
          }
        }
        return true;
      }
      case 'data.window': {
        const event: ImDataWindowEvent = {
          channelId: pickString(frame.channelId) ?? '',
          items: parseMessageList(frame.items),
          nextAfterSeq: pickString(frame.nextAfterSeq) ?? '0',
          hasMore: frame.hasMore === true,
          trimmedThroughSeq: pickString(frame.trimmedThroughSeq) ?? '0',
          ackedSeq: pickString(frame.ackedSeq) ?? '0',
        };
        for (const handler of this.windowHandlers) {
          handler(event);
        }
        return true;
      }
      case 'data.acked': {
        const event: ImDataAckEvent = {
          channelId: pickString(frame.channelId) ?? '',
          ackedSeq: pickString(frame.ackedSeq) ?? '0',
          trimmedThroughSeq: pickString(frame.trimmedThroughSeq) ?? '0',
        };
        for (const handler of this.ackedHandlers) {
          handler(event);
        }
        return true;
      }
      case 'data.subscribed': {
        const channels = Array.isArray(frame.channels)
          ? frame.channels.filter(isRecord).map((item) => {
              const deliveryClass = pickString(item.deliveryClass);
              const allowedProtocols = Array.isArray(item.allowedProtocols)
                ? item.allowedProtocols.filter((value): value is string => typeof value === 'string')
                : [];
              return {
                channelId: pickString(item.channelId) ?? '',
                mode: pickString(item.mode) ?? 'group',
                deliveryClass: (deliveryClass === 'standard' || deliveryClass === 'bulk'
                  ? deliveryClass
                  : 'realtime') as ImDataDeliveryClass,
                allowedProtocols: allowedProtocols as ImDataTransportProtocol[],
                latestSeq: pickString(item.latestSeq) ?? '0',
                ackedSeq: pickString(item.ackedSeq) ?? '0',
                pendingCount: pickString(item.pendingCount) ?? '0',
              };
            })
          : [];
        const event: ImDataSubscribedEvent = { channels };
        for (const handler of this.subscribedHandlers) {
          handler(event);
        }
        return true;
      }
      default:
        return false;
    }
  }

  private subscribeHandler<T>(set: Set<T>, handler: T): () => void {
    set.add(handler);
    return () => {
      set.delete(handler);
    };
  }

  private assertReady(): void {
    if (!this.runtime.isReady()) {
      throw new Error('Data stream is not connected yet.');
    }
  }

  private udpSessionTokenField(): Record<string, string> {
    if (!this.runtime.isUdpTransport()) {
      return {};
    }
    const token = this.runtime.getUdpSessionToken();
    return token ? { dataSessionToken: token } : {};
  }

  private flushSubscriptions(): void {
    if (!this.pendingSubscriptionFlush || !this.runtime.isReady()) {
      return;
    }
    this.pendingSubscriptionFlush = false;
    const body: Record<string, unknown> = {
      type: 'data.subscribe',
      channelIds: [...this.desiredChannels],
      ...this.udpSessionTokenField(),
    };
    this.runtime.send(DATA_SUBSCRIBE_SCHEMA, 'cmd', body);
  }

  private handleFragment(frame: Record<string, unknown>): void {
    const messageId = pickString(frame.messageId);
    const fragmentCountRaw = frame.fragmentCount;
    const fragmentIndexRaw = frame.fragmentIndex;
    const totalBytesRaw = frame.totalBytes;
    const fragmentCount = typeof fragmentCountRaw === 'number'
      ? fragmentCountRaw
      : Number(pickString(fragmentCountRaw));
    const fragmentIndex = typeof fragmentIndexRaw === 'number'
      ? fragmentIndexRaw
      : Number(pickString(fragmentIndexRaw));
    const totalBytes = typeof totalBytesRaw === 'number'
      ? totalBytesRaw
      : Number(pickString(totalBytesRaw));
    const checksum = pickString(frame.checksum);
    const payloadBase64 = typeof frame.payload === 'string' ? frame.payload : '';
    if (
      !messageId
      || !Number.isInteger(fragmentCount)
      || fragmentCount <= 0
      || !Number.isInteger(fragmentIndex)
      || fragmentIndex < 0
      || fragmentIndex >= fragmentCount
      || !Number.isInteger(totalBytes)
      || totalBytes <= 0
      || totalBytes > MAX_PENDING_FRAGMENT_BYTES
      || !checksum
      || !payloadBase64
    ) {
      this.emitError('data_fragment_invalid', 'Received malformed data fragment.');
      return;
    }
    let pending = this.fragments.get(messageId);
    if (!pending) {
      if (this.fragments.size >= MAX_PENDING_FRAGMENT_MESSAGES) {
        const oldestKey = this.fragments.keys().next().value as string | undefined;
        if (oldestKey) {
          this.fragments.delete(oldestKey);
        }
      }
      pending = {
        fragmentCount,
        totalBytes,
        checksum,
        meta: { ...frame },
        chunks: new Map(),
        receivedBytes: 0,
        createdAt: Date.now(),
      };
      this.fragments.set(messageId, pending);
    }
    if (
      pending.fragmentCount !== fragmentCount
      || pending.totalBytes !== totalBytes
      || pending.checksum !== checksum
    ) {
      this.fragments.delete(messageId);
      this.emitError('data_fragment_invalid', 'Conflicting data fragment metadata.');
      return;
    }
    if (pending.chunks.has(fragmentIndex)) {
      return;
    }
    const chunk = decodeDataPayload(payloadBase64);
    if (pending.receivedBytes + chunk.length > pending.totalBytes) {
      this.fragments.delete(messageId);
      this.emitError('data_fragment_invalid', 'Data fragment exceeds declared total bytes.');
      return;
    }
    pending.chunks.set(fragmentIndex, chunk);
    pending.receivedBytes += chunk.length;
    if (pending.chunks.size < pending.fragmentCount) {
      return;
    }
    this.fragments.delete(messageId);
    if (pending.receivedBytes !== pending.totalBytes) {
      this.emitError('data_fragment_invalid', 'Reassembled data payload length mismatch.');
      return;
    }
    const assembled = new Uint8Array(pending.totalBytes);
    let offset = 0;
    for (let index = 0; index < pending.fragmentCount; index += 1) {
      const chunkPart = pending.chunks.get(index);
      if (!chunkPart) {
        this.emitError('data_fragment_invalid', 'Reassembled data payload is incomplete.');
        return;
      }
      assembled.set(chunkPart, offset);
      offset += chunkPart.length;
    }
    if (fnv1a64(assembled).toString() !== checksum) {
      this.emitError('data_fragment_invalid', 'Reassembled data payload checksum mismatch.');
      return;
    }
    const message = parseMessageView({
      ...pending.meta,
      payload: encodeDataPayload(assembled),
      payloadBytes: String(assembled.length),
    });
    if (!message) {
      this.emitError('data_fragment_invalid', 'Reassembled data message metadata is invalid.');
      return;
    }
    const event: ImDataFrameEvent = {
      channelId: message.channelId,
      ...(pickString(pending.meta.channelMode)
        ? { channelMode: pickString(pending.meta.channelMode) }
        : {}),
      message,
      receivedAt: new Date().toISOString(),
    };
    for (const handler of this.frameHandlers) {
      handler(event);
    }
  }

  private emitError(code: string, message: string): void {
    for (const handler of this.errorHandlers) {
      handler({ code, message });
    }
  }
}

export function createImDataStream(runtime: DataStreamRuntimeOptions): ImDataStreamController {
  return new ImDataStreamImpl(runtime);
}

export function openDataStreamPayload(message: ImDataMessage): Uint8Array {
  return decodeDataPayload(message.payload);
}
