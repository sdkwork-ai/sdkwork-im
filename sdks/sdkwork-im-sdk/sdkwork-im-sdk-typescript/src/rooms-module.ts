import type {
  CreateConversationResult,
  EnterRoomResponse,
  PostMessageRequest,
  PostMessageResult,
  RoomDissolveResult,
  RoomView,
  UpdateRoomRequest,
} from '../generated/server-openapi/dist/index.js';
import type { ConversationMessageListResponse } from './openapi-compat-types.js';
import { requireStringIdentifier } from './identifier-boundary.js';
import type {
  ImCreateRoomRequest,
  ImRoomListParams,
  ImRoomPage,
  ImTransportClientLike,
  MessageHistoryListParams,
} from './transport-client-like.js';

export const IM_GAME_QUICK_CHAT_SCHEMA =
  'urn:sdkwork:sdkwork-im:message:custom:game.quick_chat';
export const IM_GAME_EMOTE_SCHEMA =
  'urn:sdkwork:sdkwork-im:message:custom:game.emote';
export const IM_GAME_SYSTEM_NOTICE_SCHEMA =
  'urn:sdkwork:sdkwork-im:message:custom:game.system_notice';
export const IM_GAME_MOVE_SCHEMA_PREFIX =
  'urn:sdkwork:sdkwork-im:message:custom:game.';

export interface ImRoomMessagesModuleLike {
  list(roomId: string, params?: MessageHistoryListParams): Promise<ConversationMessageListResponse>;
  create(roomId: string, body: PostMessageRequest): Promise<PostMessageResult>;
}

export interface ImPostGameQuickChatOptions {
  locale?: string;
  clientMsgId?: string;
  summary?: string;
}

export interface ImPostGameEmoteOptions {
  slot?: number;
  clientMsgId?: string;
  summary?: string;
}

export interface ImPostGameSystemNoticeOptions {
  noticeId?: string;
  clientMsgId?: string;
  summary?: string;
}

export interface ImPostGameMoveOptions {
  gameKey: string;
  payload: Record<string, unknown>;
  summary?: string;
  clientMsgId?: string;
}

export class ImRoomMessagesModule {
  constructor(private readonly transportClient: ImTransportClientLike) {}

  list(
    roomId: string,
    params?: MessageHistoryListParams,
  ): Promise<ConversationMessageListResponse> {
    return this.transportClient.chat.rooms.messages.list(
      requireStringIdentifier(roomId, 'roomId'),
      params,
    );
  }

  create(roomId: string, body: PostMessageRequest): Promise<PostMessageResult> {
    return this.transportClient.chat.rooms.messages.create(
      requireStringIdentifier(roomId, 'roomId'),
      body,
    );
  }
}

export class ImRoomsModule {
  readonly messages: ImRoomMessagesModule;

  constructor(private readonly transportClient: ImTransportClientLike) {
    this.messages = new ImRoomMessagesModule(transportClient);
  }

  create(body: ImCreateRoomRequest): Promise<CreateConversationResult> {
    return this.transportClient.chat.rooms.create(body);
  }

  list(params?: ImRoomListParams): Promise<ImRoomPage> {
    return this.transportClient.chat.rooms.list(params);
  }

  get(roomId: string): Promise<RoomView> {
    return this.transportClient.chat.rooms.retrieve(
      requireStringIdentifier(roomId, 'roomId'),
    );
  }

  update(roomId: string, body: UpdateRoomRequest): Promise<RoomView> {
    return this.transportClient.chat.rooms.update(
      requireStringIdentifier(roomId, 'roomId'),
      body,
    );
  }

  dissolve(roomId: string): Promise<RoomDissolveResult> {
    return this.transportClient.chat.rooms.dissolve(
      requireStringIdentifier(roomId, 'roomId'),
    );
  }

  enter(roomId: string): Promise<EnterRoomResponse> {
    return this.transportClient.chat.rooms.enter(
      requireStringIdentifier(roomId, 'roomId'),
    );
  }

  leave(roomId: string): Promise<EnterRoomResponse> {
    return this.transportClient.chat.rooms.leave(
      requireStringIdentifier(roomId, 'roomId'),
    );
  }

  private postGameDataPart(
    roomId: string,
    schemaRef: string,
    payload: Record<string, unknown>,
    summary: string,
    clientMsgId?: string,
  ): Promise<PostMessageResult> {
    return this.messages.create(roomId, {
      clientMsgId,
      summary,
      parts: [{
        kind: 'data',
        schemaRef,
        encoding: 'application/json',
        payload: JSON.stringify(payload),
      }],
    });
  }

  postGameQuickChat(
    roomId: string,
    phraseId: string,
    options: ImPostGameQuickChatOptions = {},
  ): Promise<PostMessageResult> {
    const normalized = phraseId.trim();
    if (!normalized) {
      throw new Error('game quick chat phraseId must not be empty.');
    }
    const locale = options.locale?.trim();
    return this.postGameDataPart(
      roomId,
      IM_GAME_QUICK_CHAT_SCHEMA,
      { phraseId: normalized, ...(locale ? { locale } : {}) },
      options.summary ?? `Quick chat: ${normalized}`,
      options.clientMsgId,
    );
  }

  postGameEmote(
    roomId: string,
    emoteId: string,
    options: ImPostGameEmoteOptions = {},
  ): Promise<PostMessageResult> {
    const normalized = emoteId.trim();
    if (!normalized) {
      throw new Error('game emoteId must not be empty.');
    }
    return this.postGameDataPart(
      roomId,
      IM_GAME_EMOTE_SCHEMA,
      {
        emoteId: normalized,
        ...(options.slot !== undefined ? { slot: options.slot } : {}),
      },
      options.summary ?? `Emote: ${normalized}`,
      options.clientMsgId,
    );
  }

  postGameSystemNotice(
    roomId: string,
    text: string,
    options: ImPostGameSystemNoticeOptions = {},
  ): Promise<PostMessageResult> {
    const normalized = text.trim();
    if (!normalized) {
      throw new Error('game system notice text must not be empty.');
    }
    const noticeId = options.noticeId?.trim();
    return this.postGameDataPart(
      roomId,
      IM_GAME_SYSTEM_NOTICE_SCHEMA,
      { text: normalized, ...(noticeId ? { noticeId } : {}) },
      options.summary ?? `Notice: ${normalized}`,
      options.clientMsgId,
    );
  }

  postGameMove(
    roomId: string,
    options: ImPostGameMoveOptions,
  ): Promise<PostMessageResult> {
    const gameKey = options.gameKey.trim();
    if (!gameKey) {
      throw new Error('gameKey must not be empty.');
    }
    if (gameKey.length > 64 || /[\s/]/u.test(gameKey)) {
      throw new Error('gameKey must be at most 64 characters without whitespace or slashes.');
    }
    return this.postGameDataPart(
      roomId,
      `${IM_GAME_MOVE_SCHEMA_PREFIX}${gameKey}.move`,
      options.payload,
      options.summary ?? 'game move',
      options.clientMsgId,
    );
  }
}
