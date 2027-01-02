import { imApiPath } from './paths';
import type { ApiRequestOptions, HttpClient } from '../http/client';

import type { CloudAddMembersRequest, CloudConversation, CloudConversationPreferences, CloudConversationPreferencesRequest, CloudCreateDirectConversationRequest, CloudCreateGameRoomRequest, CloudCreateGroupConversationRequest, CloudCreateUserRequest, CloudDevice, CloudEditMessageRequest, CloudGameRoom, CloudIssueTokenRequest, CloudMarkReadRequest, CloudMember, CloudMessage, CloudSendMessageRequest, CloudSyncEvent, CloudToken, CloudTransferOwnerRequest, CloudUpdateConversationRequest, CloudUpdateGameRoomRequest, CloudUpdateMemberRequest, CloudUpdateUserRequest, CloudUsageSummary, CloudUser, PageInfo } from '../types';


export interface CloudCloudGameRoomsListParams {
  pageSize?: number;
  cursor?: string;
  status?: 'active' | 'dissolved';
}

export class CloudCloudGameRoomsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List application game rooms */
  async list(params?: CloudCloudGameRoomsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudGameRoom[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudGameRoom[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/game_rooms`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create an application game room */
  async create(body: CloudCreateGameRoomRequest, requestOptions?: ApiRequestOptions): Promise<CloudGameRoom> {
    return this.client.request<CloudGameRoom>(imApiPath(`/cloud/game_rooms`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve an application game room */
  async retrieve(roomId: string, requestOptions?: ApiRequestOptions): Promise<CloudGameRoom> {
    return this.client.request<CloudGameRoom>(imApiPath(`/cloud/game_rooms/${serializePathParameter(roomId, { name: 'roomId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update an application game room */
  async update(roomId: string, body: CloudUpdateGameRoomRequest, requestOptions?: ApiRequestOptions): Promise<CloudGameRoom> {
    return this.client.request<CloudGameRoom>(imApiPath(`/cloud/game_rooms/${serializePathParameter(roomId, { name: 'roomId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Dissolve an application game room */
  async delete(roomId: string, requestOptions?: ApiRequestOptions): Promise<void> {
    return this.client.request<void>(imApiPath(`/cloud/game_rooms/${serializePathParameter(roomId, { name: 'roomId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any });
  }
}

export interface CloudCloudClientGameRoomsListParams {
  pageSize?: number;
  cursor?: string;
}

export class CloudCloudClientGameRoomsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List active application game rooms */
  async list(params?: CloudCloudClientGameRoomsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudGameRoom[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudGameRoom[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/client/game_rooms`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Join a game room */
  async join(roomId: string, requestOptions?: ApiRequestOptions): Promise<CloudGameRoom> {
    return this.client.request<CloudGameRoom>(imApiPath(`/cloud/client/game_rooms/${serializePathParameter(roomId, { name: 'roomId', style: 'simple', explode: false })}/join`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'item' });
  }

/** Leave a game room */
  async leave(roomId: string, requestOptions?: ApiRequestOptions): Promise<CloudGameRoom> {
    return this.client.request<CloudGameRoom>(imApiPath(`/cloud/client/game_rooms/${serializePathParameter(roomId, { name: 'roomId', style: 'simple', explode: false })}/leave`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudClientSessionsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Revoke a user session */
  async revoke(sessionId: string, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(imApiPath(`/cloud/client/sessions/${serializePathParameter(sessionId, { name: 'sessionId', style: 'simple', explode: false })}/revoke`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'command' });
  }
}

export class CloudCloudClientMeDevicesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List the current user devices */
  async list(requestOptions?: ApiRequestOptions): Promise<{ items: CloudDevice[]; pageInfo: PageInfo; }> {
    return this.client.request<{ items: CloudDevice[]; pageInfo: PageInfo; }>(imApiPath(`/cloud/client/me/devices`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Revoke a user device and its sessions */
  async delete(deviceId: string, requestOptions?: ApiRequestOptions): Promise<void> {
    return this.client.request<void>(imApiPath(`/cloud/client/me/devices/${serializePathParameter(deviceId, { name: 'deviceId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any });
  }
}

export interface CloudCloudClientSyncListParams {
  since?: string;
  pageSize?: number;
}

export class CloudCloudClientSyncApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List per-user sync events after a sequence */
  async list(params?: CloudCloudClientSyncListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudSyncEvent[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'since', value: params?.since, style: 'form', explode: true, allowReserved: false },
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudSyncEvent[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/client/sync`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }
}

export interface CloudCloudClientMembersListParams {
  pageSize?: number;
  cursor?: string;
}

export class CloudCloudClientMembersApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List conversation members */
  async list(conversationId: string, params?: CloudCloudClientMembersListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudMember[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudMember[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/members`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Add group conversation members */
  async create(conversationId: string, body: CloudAddMembersRequest, requestOptions?: ApiRequestOptions): Promise<CloudConversation> {
    return this.client.request<CloudConversation>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/members`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Remove a group conversation member */
  async delete(conversationId: string, userId: string, requestOptions?: ApiRequestOptions): Promise<void> {
    return this.client.request<void>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/members/${serializePathParameter(userId, { name: 'userId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'DELETE' as any });
  }

/** Update a conversation member */
  async update(conversationId: string, userId: string, body: CloudUpdateMemberRequest, requestOptions?: ApiRequestOptions): Promise<CloudMember> {
    return this.client.request<CloudMember>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/members/${serializePathParameter(userId, { name: 'userId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface CloudCloudClientMessagesListParams {
  pageSize?: number;
  beforeSeq?: string;
  afterSeq?: string;
}

export class CloudCloudClientMessagesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List conversation history */
  async list(conversationId: string, params?: CloudCloudClientMessagesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudMessage[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'before_seq', value: params?.beforeSeq, style: 'form', explode: true, allowReserved: false },
      { name: 'after_seq', value: params?.afterSeq, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudMessage[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/messages`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Send a message as the current user */
  async create(conversationId: string, body: CloudSendMessageRequest, requestOptions?: ApiRequestOptions): Promise<CloudMessage> {
    return this.client.request<CloudMessage>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/messages`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Edit a message sent by the current user */
  async update(conversationId: string, messageId: string, body: CloudEditMessageRequest, requestOptions?: ApiRequestOptions): Promise<CloudMessage> {
    return this.client.request<CloudMessage>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/messages/${serializePathParameter(messageId, { name: 'messageId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Recall a message */
  async recall(conversationId: string, messageId: string, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/messages/${serializePathParameter(messageId, { name: 'messageId', style: 'simple', explode: false })}/recall`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'command' });
  }
}

export class CloudCloudClientConversationsPreferencesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Update per-user conversation preferences */
  async update(conversationId: string, body: CloudConversationPreferencesRequest, requestOptions?: ApiRequestOptions): Promise<CloudConversationPreferences> {
    return this.client.request<CloudConversationPreferences>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/preferences`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PUT' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface CloudCloudClientConversationsListParams {
  pageSize?: number;
  cursor?: string;
}

export class CloudCloudClientConversationsApi {
  private client: HttpClient;
  public readonly preferences: CloudCloudClientConversationsPreferencesApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.preferences = new CloudCloudClientConversationsPreferencesApi(client);
  }


/** List the current user inbox */
  async list(params?: CloudCloudClientConversationsListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudConversation[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudConversation[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/client/conversations`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Retrieve a conversation */
  async retrieve(conversationId: string, requestOptions?: ApiRequestOptions): Promise<CloudConversation> {
    return this.client.request<CloudConversation>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update group conversation metadata */
  async update(conversationId: string, body: CloudUpdateConversationRequest, requestOptions?: ApiRequestOptions): Promise<CloudConversation> {
    return this.client.request<CloudConversation>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Mark a conversation read through a sequence */
  async read(conversationId: string, body: CloudMarkReadRequest, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/read`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }

/** Leave a conversation */
  async leave(conversationId: string, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/leave`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'command' });
  }

/** Dissolve a group conversation */
  async dissolve(conversationId: string, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/dissolve`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'command' });
  }

/** Transfer group ownership */
  async transfer(conversationId: string, body: CloudTransferOwnerRequest, requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(imApiPath(`/cloud/client/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/transfer`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'command' });
  }
}

export class CloudCloudClientGroupConversationsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create a group conversation */
  async create(body: CloudCreateGroupConversationRequest, requestOptions?: ApiRequestOptions): Promise<CloudConversation> {
    return this.client.request<CloudConversation>(imApiPath(`/cloud/client/conversations/groups`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudClientDirectConversationsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create or reuse a direct conversation */
  async create(body: CloudCreateDirectConversationRequest, requestOptions?: ApiRequestOptions): Promise<CloudConversation> {
    return this.client.request<CloudConversation>(imApiPath(`/cloud/client/conversations/direct`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudClientMeApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve the current application user */
  async retrieve(requestOptions?: ApiRequestOptions): Promise<CloudUser> {
    return this.client.request<CloudUser>(imApiPath(`/cloud/client/me`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudClientApi {
  private client: HttpClient;
  public readonly me: CloudCloudClientMeApi;
  public readonly directConversations: CloudCloudClientDirectConversationsApi;
  public readonly groupConversations: CloudCloudClientGroupConversationsApi;
  public readonly conversations: CloudCloudClientConversationsApi;
  public readonly messages: CloudCloudClientMessagesApi;
  public readonly members: CloudCloudClientMembersApi;
  public readonly sync: CloudCloudClientSyncApi;
  public readonly meDevices: CloudCloudClientMeDevicesApi;
  public readonly sessions: CloudCloudClientSessionsApi;
  public readonly gameRooms: CloudCloudClientGameRoomsApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.me = new CloudCloudClientMeApi(client);
    this.directConversations = new CloudCloudClientDirectConversationsApi(client);
    this.groupConversations = new CloudCloudClientGroupConversationsApi(client);
    this.conversations = new CloudCloudClientConversationsApi(client);
    this.messages = new CloudCloudClientMessagesApi(client);
    this.members = new CloudCloudClientMembersApi(client);
    this.sync = new CloudCloudClientSyncApi(client);
    this.meDevices = new CloudCloudClientMeDevicesApi(client);
    this.sessions = new CloudCloudClientSessionsApi(client);
    this.gameRooms = new CloudCloudClientGameRoomsApi(client);
  }


/** Revoke the current user session */
  async logout(requestOptions?: ApiRequestOptions): Promise<{ accepted: true; resourceId?: string; status?: string; }> {
    return this.client.request<{ accepted: true; resourceId?: string; status?: string; }>(imApiPath(`/cloud/client/logout`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, sdkworkUnwrapKind: 'command' });
  }
}

export interface CloudCloudUsageRetrieveParams {
  period?: string;
}

export class CloudCloudUsageApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve application usage for a calendar month */
  async retrieve(params?: CloudCloudUsageRetrieveParams, requestOptions?: ApiRequestOptions): Promise<CloudUsageSummary> {
    const query = buildQueryString([
      { name: 'period', value: params?.period, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<CloudUsageSummary>(appendQueryString(imApiPath(`/cloud/usage`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudGroupsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Create an application group conversation */
  async create(body: CloudCreateGroupConversationRequest, requestOptions?: ApiRequestOptions): Promise<CloudConversation> {
    return this.client.request<CloudConversation>(imApiPath(`/cloud/conversations/groups`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface CloudCloudMessagesListParams {
  pageSize?: number;
  beforeSeq?: string;
  afterSeq?: string;
}

export class CloudCloudMessagesApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** List application conversation messages */
  async list(conversationId: string, params?: CloudCloudMessagesListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudMessage[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'before_seq', value: params?.beforeSeq, style: 'form', explode: true, allowReserved: false },
      { name: 'after_seq', value: params?.afterSeq, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudMessage[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/messages`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Send a message as the application or an application user */
  async create(conversationId: string, body: CloudSendMessageRequest, requestOptions?: ApiRequestOptions): Promise<CloudMessage> {
    return this.client.request<CloudMessage>(imApiPath(`/cloud/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}/messages`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudConversationsApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Retrieve an application conversation */
  async retrieve(conversationId: string, requestOptions?: ApiRequestOptions): Promise<CloudConversation> {
    return this.client.request<CloudConversation>(imApiPath(`/cloud/conversations/${serializePathParameter(conversationId, { name: 'conversationId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }
}

export class CloudCloudUsersTokensApi {
  private client: HttpClient;

  constructor(client: HttpClient) {
    this.client = client;
  }


/** Issue an application user login token */
  async create(userId: string, body: CloudIssueTokenRequest, requestOptions?: ApiRequestOptions): Promise<CloudToken> {
    return this.client.request<CloudToken>(imApiPath(`/cloud/users/${serializePathParameter(userId, { name: 'userId', style: 'simple', explode: false })}/tokens`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export interface CloudCloudUsersListParams {
  pageSize?: number;
  cursor?: string;
  status?: string;
}

export class CloudCloudUsersApi {
  private client: HttpClient;
  public readonly tokens: CloudCloudUsersTokensApi;

  constructor(client: HttpClient) {
    this.client = client;
    this.tokens = new CloudCloudUsersTokensApi(client);
  }


/** List application users */
  async list(params?: CloudCloudUsersListParams, requestOptions?: ApiRequestOptions): Promise<{ items: CloudUser[]; pageInfo: PageInfo; }> {
    const query = buildQueryString([
      { name: 'page_size', value: params?.pageSize, style: 'form', explode: true, allowReserved: false },
      { name: 'cursor', value: params?.cursor, style: 'form', explode: true, allowReserved: false },
      { name: 'status', value: params?.status, style: 'form', explode: true, allowReserved: false },
    ]);
    return this.client.request<{ items: CloudUser[]; pageInfo: PageInfo; }>(appendQueryString(imApiPath(`/cloud/users`), query), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'page' });
  }

/** Create an application user */
  async create(body: CloudCreateUserRequest, requestOptions?: ApiRequestOptions): Promise<CloudUser> {
    return this.client.request<CloudUser>(imApiPath(`/cloud/users`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'POST' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }

/** Retrieve an application user */
  async retrieve(userId: string, requestOptions?: ApiRequestOptions): Promise<CloudUser> {
    return this.client.request<CloudUser>(imApiPath(`/cloud/users/${serializePathParameter(userId, { name: 'userId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'GET' as any, sdkworkUnwrapKind: 'item' });
  }

/** Update an application user */
  async update(userId: string, body: CloudUpdateUserRequest, requestOptions?: ApiRequestOptions): Promise<CloudUser> {
    return this.client.request<CloudUser>(imApiPath(`/cloud/users/${serializePathParameter(userId, { name: 'userId', style: 'simple', explode: false })}`), { ...(requestOptions?.signal !== undefined ? { signal: requestOptions.signal } : {}), ...(requestOptions?.timeout !== undefined ? { timeout: requestOptions.timeout } : {}), method: 'PATCH' as any, body, contentType: 'application/json', sdkworkUnwrapKind: 'item' });
  }
}

export class CloudApi {
  public readonly cloudUsers: CloudCloudUsersApi;
  public readonly cloudConversations: CloudCloudConversationsApi;
  public readonly cloudMessages: CloudCloudMessagesApi;
  public readonly cloudGroups: CloudCloudGroupsApi;
  public readonly cloudUsage: CloudCloudUsageApi;
  public readonly cloudClient: CloudCloudClientApi;
  public readonly cloudGameRooms: CloudCloudGameRoomsApi;

  constructor(client: HttpClient) {
    this.cloudUsers = new CloudCloudUsersApi(client);
    this.cloudConversations = new CloudCloudConversationsApi(client);
    this.cloudMessages = new CloudCloudMessagesApi(client);
    this.cloudGroups = new CloudCloudGroupsApi(client);
    this.cloudUsage = new CloudCloudUsageApi(client);
    this.cloudClient = new CloudCloudClientApi(client);
    this.cloudGameRooms = new CloudCloudGameRoomsApi(client);
  }

}

export function createCloudApi(client: HttpClient): CloudApi {
  return new CloudApi(client);
}

function appendQueryString(path: string, rawQueryString: string): string {
  const query = rawQueryString.replace(/^\?+/, '');
  if (!query) {
    return path;
  }
  return path.includes('?') ? `${path}&${query}` : `${path}?${query}`;
}

interface PathParameterSpec {
  name: string;
  style: string;
  explode: boolean;
}

function serializePathParameter(value: unknown, spec: PathParameterSpec): string {
  if (value === undefined || value === null) {
    return '';
  }

  const style = spec.style || 'simple';
  if (Array.isArray(value)) {
    return serializePathArray(spec.name, value, style, spec.explode);
  }
  if (typeof value === 'object') {
    return serializePathObject(spec.name, value as Record<string, unknown>, style, spec.explode);
  }
  return pathPrefix(spec.name, style, false) + encodePathValue(serializePathPrimitive(value));
}

function serializePathArray(name: string, values: unknown[], style: string, explode: boolean): string {
  const serialized = values
    .filter((item) => item !== undefined && item !== null)
    .map((item) => encodePathValue(serializePathPrimitive(item)));
  if (serialized.length === 0) {
    return pathPrefix(name, style, false);
  }
  if (style === 'matrix') {
    return explode
      ? serialized.map((item) => `;${name}=${item}`).join('')
      : `;${name}=${serialized.join(',')}`;
  }
  return pathPrefix(name, style, false) + serialized.join(explode ? '.' : ',');
}

function serializePathObject(name: string, value: Record<string, unknown>, style: string, explode: boolean): string {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return pathPrefix(name, style, true);
  }
  if (style === 'matrix') {
    return explode
      ? entries.map(([key, entryValue]) => `;${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join('')
      : `;${name}=${entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',')}`;
  }
  const serialized = explode
    ? entries.map(([key, entryValue]) => `${encodePathValue(key)}=${encodePathValue(serializePathPrimitive(entryValue))}`).join(style === 'label' ? '.' : ',')
    : entries.flatMap(([key, entryValue]) => [encodePathValue(key), encodePathValue(serializePathPrimitive(entryValue))]).join(',');
  return pathPrefix(name, style, true) + serialized;
}

function pathPrefix(name: string, style: string, _objectValue: boolean): string {
  if (style === 'label') return '.';
  if (style === 'matrix') return `;${name}`;
  return '';
}

function encodePathValue(value: string): string {
  return encodeURIComponent(value);
}

function serializePathPrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}
interface QueryParameterSpec {
  name: string;
  value: unknown;
  style: string;
  explode: boolean;
  allowReserved: boolean;
  contentType?: string;
}

function buildQueryString(parameters: QueryParameterSpec[]): string {
  const pairs: string[] = [];
  for (const parameter of parameters) {
    appendSerializedParameter(pairs, parameter);
  }
  return pairs.join('&');
}

function appendSerializedParameter(pairs: string[], parameter: QueryParameterSpec): void {
  if (parameter.value === undefined || parameter.value === null) {
    return;
  }

  if (parameter.contentType) {
    pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(JSON.stringify(parameter.value), parameter.allowReserved)}`);
    return;
  }

  const style = parameter.style || 'form';
  if (style === 'deepObject') {
    appendDeepObjectParameter(pairs, parameter.name, parameter.value, parameter.allowReserved);
    return;
  }

  if (Array.isArray(parameter.value)) {
    appendArrayParameter(pairs, parameter.name, parameter.value, style, parameter.explode, parameter.allowReserved);
    return;
  }

  if (typeof parameter.value === 'object') {
    appendObjectParameter(pairs, parameter.name, parameter.value as Record<string, unknown>, style, parameter.explode, parameter.allowReserved);
    return;
  }

  pairs.push(`${encodeQueryComponent(parameter.name)}=${encodeQueryValue(serializePrimitive(parameter.value), parameter.allowReserved)}`);
}

function appendArrayParameter(
  pairs: string[],
  name: string,
  value: unknown[],
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const values = value
    .filter((item) => item !== undefined && item !== null)
    .map((item) => serializePrimitive(item));
  if (values.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const item of values) {
      pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(item, allowReserved)}`);
    }
    return;
  }

  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(values.join(','), allowReserved)}`);
}

function appendObjectParameter(
  pairs: string[],
  name: string,
  value: Record<string, unknown>,
  style: string,
  explode: boolean,
  allowReserved: boolean,
): void {
  const entries = Object.entries(value).filter(([, entryValue]) => entryValue !== undefined && entryValue !== null);
  if (entries.length === 0) {
    return;
  }

  if (style === 'form' && explode) {
    for (const [key, entryValue] of entries) {
      pairs.push(`${encodeQueryComponent(key)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
    }
    return;
  }

  const serialized = entries.flatMap(([key, entryValue]) => [key, serializePrimitive(entryValue)]).join(',');
  pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serialized, allowReserved)}`);
}

function appendDeepObjectParameter(
  pairs: string[],
  name: string,
  value: unknown,
  allowReserved: boolean,
): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    pairs.push(`${encodeQueryComponent(name)}=${encodeQueryValue(serializePrimitive(value), allowReserved)}`);
    return;
  }

  for (const [key, entryValue] of Object.entries(value as Record<string, unknown>)) {
    if (entryValue === undefined || entryValue === null) {
      continue;
    }
    pairs.push(`${encodeQueryComponent(`${name}[${key}]`)}=${encodeQueryValue(serializePrimitive(entryValue), allowReserved)}`);
  }
}

function serializePrimitive(value: unknown): string {
  if (value instanceof Date) {
    return value.toISOString();
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

function encodeQueryComponent(value: string): string {
  return encodeURIComponent(value);
}

function encodeQueryValue(value: string, allowReserved: boolean): string {
  const encoded = encodeURIComponent(value);
  if (!allowReserved) {
    return encoded;
  }
  return encoded.replace(/%3A/gi, ':')
    .replace(/%2F/gi, '/')
    .replace(/%3F/gi, '?')
    .replace(/%23/gi, '#')
    .replace(/%5B/gi, '[')
    .replace(/%5D/gi, ']')
    .replace(/%40/gi, '@')
    .replace(/%21/gi, '!')
    .replace(/%24/gi, '$')
    .replace(/%26/gi, '&')
    .replace(/%27/gi, "'")
    .replace(/%28/gi, '(')
    .replace(/%29/gi, ')')
    .replace(/%2A/gi, '*')
    .replace(/%2B/gi, '+')
    .replace(/%2C/gi, ',')
    .replace(/%3B/gi, ';')
    .replace(/%3D/gi, '=');
}
