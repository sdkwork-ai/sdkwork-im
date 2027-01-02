//! Authored cloud multi-tenant integration facade.
//!
//! The generated transport owns HTTP paths, envelopes, and DTOs. This module
//! provides two explicit credential modes for rapid integration without
//! mixing them:
//!
//! - SDKWork IAM mode: `createSdkworkIamClient` uses the platform dual-token
//!   pair for `/im/v3/api/chat` and other IAM-scoped IM surfaces.
//! - Third-party application-owned user mode: `CloudServerClient` authenticates
//!   with an application server key (`imsk_...`) for server-side user,
//!   token, conversation, message, and usage management; `CloudAppUserClient`
//!   authenticates with an application user token (`imut.<payload>.<signature>`) in both
//!   `Authorization` and `Access-Token` for client-side messaging and sync.

import { SdkworkImClient as GeneratedSdkworkImClient } from '../generated/server-openapi/dist/index.js';
import type {
  CloudAddMembersRequest,
  CloudApi,
  CloudConversation,
  CloudConversationPreferences,
  CloudConversationPreferencesRequest,
  CloudCreateDirectConversationRequest,
  CloudCreateGameRoomRequest,
  CloudCreateGroupConversationRequest,
  CloudCreateUserRequest,
  CloudDevice,
  CloudEditMessageRequest,
  CloudGameRoom,
  CloudIssueTokenRequest,
  CloudMarkReadRequest,
  CloudMember,
  CloudMessage,
  CloudSendMessageRequest,
  CloudSyncEvent,
  CloudToken,
  CloudTransferOwnerRequest,
  CloudUpdateConversationRequest,
  CloudUpdateGameRoomRequest,
  CloudUpdateMemberRequest,
  CloudUpdateUserRequest,
  CloudUsageSummary,
  CloudUser,
  PageInfo,
} from '../generated/server-openapi/dist/index.js';
import { ImSdkClient, type ImSdkClientOptions } from './sdk.js';

export interface CloudCallOptions {
  signal?: AbortSignal;
  timeout?: number;
}

export interface CloudServerClientOptions {
  /** IM gateway base URL, e.g. `https://im.example.com`. */
  baseUrl: string;
  /** Application server key (`imsk_...`), returned once at credential creation. */
  serverKey: string;
  timeout?: number;
  headers?: Record<string, string>;
}

export interface CloudAppUserClientOptions {
  /** IM gateway base URL, e.g. `https://im.example.com`. */
  baseUrl: string;
  /** Device-bound application user token (`imut.<payload>.<signature>`) issued by the customer server. */
  appUserToken: string;
  timeout?: number;
  headers?: Record<string, string>;
}

export interface CloudProfileSyncOptions extends CloudCallOptions {
  /** Last processed per-user event sequence (decimal int64 string). */
  since?: string;
  pageSize?: number;
  /** Bounded page walk for a single sync call. Defaults to 10 pages. */
  maxPages?: number;
}

export interface CloudProfileSyncResult {
  profile: CloudUser;
  events: CloudSyncEvent[];
  nextEventSeq: string;
  profileUpdated: boolean;
  hasMore: boolean;
}

export interface CloudMessagePage {
  items: CloudMessage[];
  pageInfo: PageInfo;
}

export interface CloudGameRoomPage {
  items: CloudGameRoom[];
  pageInfo: PageInfo;
}

export interface CloudListGameRoomsParams {
  pageSize?: number;
  cursor?: string;
  status?: 'active' | 'dissolved';
}

function normalizeBaseUrl(value: string): string {
  const normalized = value.trim().replace(/\/+$/u, '');
  if (!normalized) {
    throw new Error('IM Cloud SDK requires a non-empty baseUrl.');
  }
  return normalized;
}

function requireCredential(
  value: string | undefined,
  prefix: string,
  label: string,
): string {
  const normalized = typeof value === 'string' ? value.trim() : '';
  if (!normalized.startsWith(prefix)) {
    throw new Error(
      `IM Cloud ${label} must start with "${prefix}"; received an unsupported credential mode.`,
    );
  }
  return normalized;
}

function requestOptions(options?: CloudCallOptions): CloudCallOptions {
  return {
    ...(options?.signal !== undefined ? { signal: options.signal } : {}),
    ...(options?.timeout !== undefined ? { timeout: options.timeout } : {}),
  };
}

/**
 * Creates an IM client bound to a verified SDKWork IAM dual-token session.
 * This is the IAM-backed mode where tenant/organization/user/session come from
 * the SDKWork platform; API keys and application user tokens are rejected.
 */
export function createSdkworkIamClient(options: ImSdkClientOptions): ImSdkClient {
  if (typeof options.apiKey === 'string' && options.apiKey.trim().length > 0) {
    throw new Error(
      'SDKWork IAM mode must use authToken + accessToken; use CloudServerClient for imsk_ server keys or CloudAppUserClient for imut. application users.',
    );
  }
  const authToken = typeof options.authToken === 'string' ? options.authToken.trim() : '';
  const accessToken = typeof options.accessToken === 'string' ? options.accessToken.trim() : '';
  const provider = options.tokenManager ?? options.tokenProvider;
  const validProvider = provider
    && typeof provider === 'object'
    && typeof (provider as { getAccessToken?: unknown }).getAccessToken === 'function'
    && typeof (provider as { getAuthToken?: unknown }).getAuthToken === 'function';
  if ((!authToken || !accessToken) && !validProvider) {
    throw new Error(
      'SDKWork IAM mode requires both authToken and accessToken, or a tokenManager/tokenProvider exposing getAccessToken and getAuthToken.',
    );
  }
  return new ImSdkClient(options);
}

/**
 * Server-side IM Cloud integration using an application server key.
 * The server key resolves the exact tenant/organization/application/environment
 * scope on the gateway; callers never send tenant or application selectors.
 */
export class CloudServerClient {
  readonly api: CloudApi;
  readonly users: CloudApi['cloudUsers'];
  readonly conversations: CloudApi['cloudConversations'];
  readonly messages: CloudApi['cloudMessages'];
  readonly groups: CloudApi['cloudGroups'];
  readonly gameRooms: CloudApi['cloudGameRooms'];
  readonly usageApi: CloudApi['cloudUsage'];

  constructor(options: CloudServerClientOptions) {
    const serverKey = requireCredential(options.serverKey, 'imsk_', 'serverKey');
    const transport = new GeneratedSdkworkImClient({
      baseUrl: normalizeBaseUrl(options.baseUrl),
      apiKey: serverKey,
      headers: options.headers,
      timeout: options.timeout,
    });
    this.api = transport.cloud;
    this.users = this.api.cloudUsers;
    this.conversations = this.api.cloudConversations;
    this.messages = this.api.cloudMessages;
    this.groups = this.api.cloudGroups;
    this.gameRooms = this.api.cloudGameRooms;
    this.usageApi = this.api.cloudUsage;
  }

  createUser(
    body: CloudCreateUserRequest,
    options?: CloudCallOptions,
  ): Promise<CloudUser> {
    return this.users.create(body, requestOptions(options));
  }

  retrieveUser(userId: string, options?: CloudCallOptions): Promise<CloudUser> {
    return this.users.retrieve(userId, requestOptions(options));
  }

  listUsers(
    params?: { pageSize?: number; cursor?: string; status?: string },
    options?: CloudCallOptions,
  ): Promise<{ items: CloudUser[]; pageInfo: PageInfo }> {
    return this.users.list(params, requestOptions(options));
  }

  /**
   * Updates an application-owned user profile. The gateway records a
   * `user.updated` per-user sync event in the same transaction so connected
   * devices can refresh their cached profile through `syncProfile`.
   */
  updateUserProfile(
    userId: string,
    patch: CloudUpdateUserRequest,
    options?: CloudCallOptions,
  ): Promise<CloudUser> {
    return this.users.update(userId, patch, requestOptions(options));
  }

  issueUserToken(
    userId: string,
    request: CloudIssueTokenRequest = {},
    options?: CloudCallOptions,
  ): Promise<CloudToken> {
    return this.users.tokens.create(userId, request, requestOptions(options));
  }

  createGroupConversation(
    body: CloudCreateGroupConversationRequest,
    options?: CloudCallOptions,
  ): Promise<CloudConversation> {
    return this.groups.create(body, requestOptions(options));
  }

  sendMessage(
    conversationId: string,
    body: CloudSendMessageRequest,
    options?: CloudCallOptions,
  ): Promise<CloudMessage> {
    return this.messages.create(conversationId, body, requestOptions(options));
  }

  listMessages(
    conversationId: string,
    params?: { pageSize?: number; beforeSeq?: string; afterSeq?: string },
    options?: CloudCallOptions,
  ): Promise<CloudMessagePage> {
    return this.messages.list(conversationId, params, requestOptions(options)) as Promise<CloudMessagePage>;
  }

  retrieveConversation(
    conversationId: string,
    options?: CloudCallOptions,
  ): Promise<CloudConversation> {
    return this.conversations.retrieve(conversationId, requestOptions(options));
  }

  retrieveUsage(period?: string, options?: CloudCallOptions): Promise<CloudUsageSummary> {
    return this.usageApi.retrieve(period ? { period } : undefined, requestOptions(options));
  }

  createGameRoom(
    body: CloudCreateGameRoomRequest,
    options?: CloudCallOptions,
  ): Promise<CloudGameRoom> {
    return this.gameRooms.create(body, requestOptions(options));
  }

  listGameRooms(
    params?: CloudListGameRoomsParams,
    options?: CloudCallOptions,
  ): Promise<CloudGameRoomPage> {
    return this.gameRooms.list(params, requestOptions(options));
  }

  retrieveGameRoom(roomId: string, options?: CloudCallOptions): Promise<CloudGameRoom> {
    return this.gameRooms.retrieve(roomId, requestOptions(options));
  }

  updateGameRoom(
    roomId: string,
    body: CloudUpdateGameRoomRequest,
    options?: CloudCallOptions,
  ): Promise<CloudGameRoom> {
    return this.gameRooms.update(roomId, body, requestOptions(options));
  }

  dissolveGameRoom(roomId: string, options?: CloudCallOptions): Promise<void> {
    return this.gameRooms.delete(roomId, requestOptions(options));
  }
}

/**
 * Application end-user client using an IM-issued application user token.
 * The same token value is sent in both Authorization and Access-Token; no
 * SDKWork account, IAM token, or server key is involved.
 */
export class CloudAppUserClient {
  readonly api: CloudApi;
  readonly clientApi: CloudApi['cloudClient'];
  readonly gameRooms: CloudApi['cloudClient']['gameRooms'];
  private readonly transport: GeneratedSdkworkImClient;

  constructor(options: CloudAppUserClientOptions) {
    const appUserToken = requireCredential(options.appUserToken, 'imut.', 'appUserToken');
    this.transport = new GeneratedSdkworkImClient({
      baseUrl: normalizeBaseUrl(options.baseUrl),
      authToken: appUserToken,
      accessToken: appUserToken,
      headers: options.headers,
      timeout: options.timeout,
    });
    this.api = this.transport.cloud;
    this.clientApi = this.api.cloudClient;
    this.gameRooms = this.clientApi.gameRooms;
  }

  me(options?: CloudCallOptions): Promise<CloudUser> {
    return this.clientApi.me.retrieve(requestOptions(options));
  }

  sync(
    params?: { since?: string; pageSize?: number },
    options?: CloudCallOptions,
  ): Promise<{ items: CloudSyncEvent[]; pageInfo: PageInfo }> {
    return this.clientApi.sync.list(params, requestOptions(options));
  }

  /**
   * Pulls per-user sync events (walking pages up to a bounded page count) and
   * refreshes the current user profile. When a `user.updated` event is present
   * on any fetched page (emitted by application user profile or status
   * updates), `profileUpdated` is true and `profile` reflects the server-side
   * update. The returned `nextEventSeq` is the cursor to pass as `since` on the
   * next call; `hasMore` reports whether the bounded page walk stopped early.
   */
  async syncProfile(options: CloudProfileSyncOptions = {}): Promise<CloudProfileSyncResult> {
    const maxPages = Math.max(1, Math.floor(options.maxPages ?? 10));
    const events: CloudSyncEvent[] = [];
    let cursor = options.since;
    let hasMore = false;
    for (let pageIndex = 0; pageIndex < maxPages; pageIndex += 1) {
      const eventsPage = await this.sync(
        { since: cursor, pageSize: options.pageSize },
        options,
      );
      events.push(...eventsPage.items);
      if (eventsPage.items.length > 0) {
        cursor = eventsPage.items[eventsPage.items.length - 1].eventSeq;
      }
      hasMore = Boolean(eventsPage.pageInfo.hasMore) && eventsPage.items.length > 0;
      if (!hasMore) {
        break;
      }
    }
    const profileUpdated = events.some((event) => event.eventType === 'user.updated');
    const profile = await this.me(options);
    const nextEventSeq = events.length > 0
      ? events[events.length - 1].eventSeq
      : (options.since ?? '0');
    return { profile, events, nextEventSeq, profileUpdated, hasMore };
  }

  listConversations(
    params?: { pageSize?: number; cursor?: string },
    options?: CloudCallOptions,
  ): Promise<{ items: CloudConversation[]; pageInfo: PageInfo }> {
    return this.clientApi.conversations.list(params, requestOptions(options));
  }

  retrieveConversation(
    conversationId: string,
    options?: CloudCallOptions,
  ): Promise<CloudConversation> {
    return this.clientApi.conversations.retrieve(conversationId, requestOptions(options));
  }

  createDirectConversation(
    body: CloudCreateDirectConversationRequest,
    options?: CloudCallOptions,
  ): Promise<CloudConversation> {
    return this.clientApi.directConversations.create(body, requestOptions(options));
  }

  createGroupConversation(
    body: CloudCreateGroupConversationRequest,
    options?: CloudCallOptions,
  ): Promise<CloudConversation> {
    return this.clientApi.groupConversations.create(body, requestOptions(options));
  }

  listMessages(
    conversationId: string,
    params?: { pageSize?: number; beforeSeq?: string; afterSeq?: string },
    options?: CloudCallOptions,
  ): Promise<CloudMessagePage> {
    return this.clientApi.messages.list(conversationId, params, requestOptions(options)) as Promise<CloudMessagePage>;
  }

  sendMessage(
    conversationId: string,
    body: CloudSendMessageRequest,
    options?: CloudCallOptions,
  ): Promise<CloudMessage> {
    return this.clientApi.messages.create(conversationId, body, requestOptions(options));
  }

  editMessage(
    conversationId: string,
    messageId: string,
    body: CloudEditMessageRequest,
    options?: CloudCallOptions,
  ): Promise<CloudMessage> {
    return this.clientApi.messages.update(conversationId, messageId, body, requestOptions(options));
  }

  recallMessage(
    conversationId: string,
    messageId: string,
    options?: CloudCallOptions,
  ): Promise<{ accepted: true; resourceId?: string; status?: string }> {
    return this.clientApi.messages.recall(conversationId, messageId, requestOptions(options));
  }

  markRead(
    conversationId: string,
    body: CloudMarkReadRequest,
    options?: CloudCallOptions,
  ): Promise<{ accepted: true; resourceId?: string; status?: string }> {
    return this.clientApi.conversations.read(conversationId, body, requestOptions(options));
  }

  updatePreferences(
    conversationId: string,
    body: CloudConversationPreferencesRequest,
    options?: CloudCallOptions,
  ): Promise<CloudConversationPreferences> {
    return this.clientApi.conversations.preferences.update(
      conversationId,
      body,
      requestOptions(options),
    );
  }

  listMembers(
    conversationId: string,
    params?: { pageSize?: number; cursor?: string },
    options?: CloudCallOptions,
  ): Promise<{ items: CloudMember[]; pageInfo: PageInfo }> {
    return this.clientApi.members.list(conversationId, params, requestOptions(options));
  }

  addMembers(
    conversationId: string,
    body: CloudAddMembersRequest,
    options?: CloudCallOptions,
  ): Promise<CloudConversation> {
    return this.clientApi.members.create(conversationId, body, requestOptions(options));
  }

  removeMember(
    conversationId: string,
    userId: string,
    options?: CloudCallOptions,
  ): Promise<void> {
    return this.clientApi.members.delete(conversationId, userId, requestOptions(options));
  }

  updateMember(
    conversationId: string,
    userId: string,
    body: CloudUpdateMemberRequest,
    options?: CloudCallOptions,
  ): Promise<CloudMember> {
    return this.clientApi.members.update(conversationId, userId, body, requestOptions(options));
  }

  updateConversation(
    conversationId: string,
    body: CloudUpdateConversationRequest,
    options?: CloudCallOptions,
  ): Promise<CloudConversation> {
    return this.clientApi.conversations.update(conversationId, body, requestOptions(options));
  }

  leaveConversation(
    conversationId: string,
    options?: CloudCallOptions,
  ): Promise<{ accepted: true; resourceId?: string; status?: string }> {
    return this.clientApi.conversations.leave(conversationId, requestOptions(options));
  }

  dissolveConversation(
    conversationId: string,
    options?: CloudCallOptions,
  ): Promise<{ accepted: true; resourceId?: string; status?: string }> {
    return this.clientApi.conversations.dissolve(conversationId, requestOptions(options));
  }

  transferOwnership(
    conversationId: string,
    body: CloudTransferOwnerRequest,
    options?: CloudCallOptions,
  ): Promise<{ accepted: true; resourceId?: string; status?: string }> {
    return this.clientApi.conversations.transfer(conversationId, body, requestOptions(options));
  }

  listDevices(options?: CloudCallOptions): Promise<{ items: CloudDevice[]; pageInfo: PageInfo }> {
    return this.clientApi.meDevices.list(requestOptions(options));
  }

  revokeDevice(deviceId: string, options?: CloudCallOptions): Promise<void> {
    return this.clientApi.meDevices.delete(deviceId, requestOptions(options));
  }

  revokeSession(
    sessionId: string,
    options?: CloudCallOptions,
  ): Promise<{ accepted: true; resourceId?: string; status?: string }> {
    return this.clientApi.sessions.revoke(sessionId, requestOptions(options));
  }

  logout(options?: CloudCallOptions): Promise<{ accepted: true; resourceId?: string; status?: string }> {
    return this.clientApi.logout(requestOptions(options));
  }

  listGameRooms(
    params?: { pageSize?: number; cursor?: string },
    options?: CloudCallOptions,
  ): Promise<CloudGameRoomPage> {
    return this.gameRooms.list(params, requestOptions(options));
  }

  joinGameRoom(roomId: string, options?: CloudCallOptions): Promise<CloudGameRoom> {
    return this.gameRooms.join(roomId, requestOptions(options));
  }

  leaveGameRoom(roomId: string, options?: CloudCallOptions): Promise<CloudGameRoom> {
    return this.gameRooms.leave(roomId, requestOptions(options));
  }
}

export function createCloudServerClient(options: CloudServerClientOptions): CloudServerClient {
  return new CloudServerClient(options);
}

export function createCloudAppUserClient(options: CloudAppUserClientOptions): CloudAppUserClient {
  return new CloudAppUserClient(options);
}
