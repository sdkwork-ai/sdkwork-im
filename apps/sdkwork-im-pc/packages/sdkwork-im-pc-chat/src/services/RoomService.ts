import type {
  ImSdkClient,
  PostMessageResult,
  RoomView,
} from '@sdkwork/im-sdk';
import { getImSdkClientWithSession } from '@sdkwork/im-pc-core/sdk/imSdkClient';
import { uuid } from '@sdkwork/utils/id';

export const SDKWORK_IM_GAME_MOVE_SCHEMA_PREFIX = 'urn:sdkwork:sdkwork-im:message:custom:game.';
export const SDKWORK_IM_GAME_QUICK_CHAT_SCHEMA =
  'urn:sdkwork:sdkwork-im:message:custom:game.quick_chat';
export const SDKWORK_IM_GAME_EMOTE_SCHEMA = 'urn:sdkwork:sdkwork-im:message:custom:game.emote';
export const SDKWORK_IM_GAME_SYSTEM_NOTICE_SCHEMA =
  'urn:sdkwork:sdkwork-im:message:custom:game.system_notice';

export type SdkworkRoomKind = 'live' | 'chat' | 'game';

export interface SdkworkRoomBinding {
  conversationId: string;
  roomId: string;
  roomKind: SdkworkRoomKind;
}

export interface CreateSdkworkRoomOptions {
  roomKind: SdkworkRoomKind;
  conversationId?: string;
  roomId?: string;
  title?: string;
  memberIds?: string[];
  maxMembers?: number;
}

export interface PostGameMoveOptions {
  conversationId: string;
  gameKey: string;
  payload: Record<string, unknown> | string;
  summary?: string;
  clientMsgId?: string;
}

export interface PostGameQuickChatOptions {
  conversationId: string;
  phraseId: string;
  locale?: string;
  clientMsgId?: string;
}

export interface PostGameEmoteOptions {
  conversationId: string;
  emoteId: string;
  slot?: number;
  clientMsgId?: string;
}

export interface PostGameSystemNoticeOptions {
  conversationId: string;
  text: string;
  noticeId?: string;
  clientMsgId?: string;
}

export interface RoomService {
  createRoom(options: CreateSdkworkRoomOptions): Promise<SdkworkRoomBinding>;
  getRoom(roomId: string): Promise<RoomView>;
  enterRoom(roomId: string): Promise<void>;
  leaveRoom(roomId: string): Promise<void>;
  postGameMove(options: PostGameMoveOptions): Promise<PostMessageResult>;
  postGameQuickChat(options: PostGameQuickChatOptions): Promise<PostMessageResult>;
  postGameEmote(options: PostGameEmoteOptions): Promise<PostMessageResult>;
  postGameSystemNotice(options: PostGameSystemNoticeOptions): Promise<PostMessageResult>;
  postRoomMessage(conversationId: string, text: string, clientMsgId?: string): Promise<PostMessageResult>;
}

export function buildGameMoveSchemaRef(gameKey: string): string {
  const normalizedKey = gameKey.trim();
  if (!normalizedKey) {
    throw new Error('game move schema key must not be empty');
  }
  return `${SDKWORK_IM_GAME_MOVE_SCHEMA_PREFIX}${normalizedKey}`;
}

function createRoomId(): string {
  return `pc-room-${uuid()}`;
}

function uniqueMemberIds(memberIds: string[] | undefined): string[] {
  if (!memberIds?.length) {
    return [];
  }
  return [...new Set(memberIds.map((memberId) => memberId.trim()).filter(Boolean))];
}

function normalizeRoomTitle(title: string | undefined, roomKind: SdkworkRoomKind): string {
  const trimmedTitle = title?.trim();
  if (trimmedTitle) {
    return trimmedTitle;
  }
  switch (roomKind) {
    case 'live':
      return 'Live room';
    case 'game':
      return 'Game room';
    default:
      return 'Chat room';
  }
}

function serializeGameMovePayload(payload: Record<string, unknown> | string): string {
  return typeof payload === 'string' ? payload : JSON.stringify(payload);
}

class SdkworkRoomService implements RoomService {
  constructor(private readonly clientFactory: () => ImSdkClient = getImSdkClientWithSession) {}

  private client(): ImSdkClient {
    return this.clientFactory();
  }

  async createRoom(options: CreateSdkworkRoomOptions): Promise<SdkworkRoomBinding> {
    const roomKind = options.roomKind;
    const roomId = options.roomId?.trim() || createRoomId();
    const result = await this.client().rooms.create({
      ...(options.conversationId?.trim() ? { conversationId: options.conversationId.trim() } : {}),
      roomId,
      roomKind,
      ...(options.maxMembers !== undefined ? { maxMembers: options.maxMembers } : {}),
    });
    const conversationId = result.conversationId;

    await this.client().conversations.updateProfile(conversationId, {
      displayName: normalizeRoomTitle(options.title, roomKind),
    });
    await this.client().conversations.updatePreferences(conversationId, { isHidden: false });

    for (const memberId of uniqueMemberIds(options.memberIds)) {
      await this.client().conversations.addMember(conversationId, {
        principalId: memberId,
        principalKind: 'user',
        role: 'member',
      });
    }

    return {
      conversationId,
      roomId,
      roomKind,
    };
  }

  async getRoom(roomId: string): Promise<RoomView> {
    return this.client().rooms.get(roomId);
  }

  async enterRoom(roomId: string): Promise<void> {
    await this.client().rooms.enter(roomId);
  }

  async leaveRoom(roomId: string): Promise<void> {
    await this.client().rooms.leave(roomId);
  }

  async postGameMove(options: PostGameMoveOptions): Promise<PostMessageResult> {
    const payload = serializeGameMovePayload(options.payload);
    return this.client().conversations.postMessage(options.conversationId, {
      clientMsgId: options.clientMsgId,
      summary: options.summary ?? 'game move',
      parts: [{
        kind: 'data',
        schemaRef: buildGameMoveSchemaRef(options.gameKey),
        encoding: 'application/json',
        payload,
      }],
    });
  }

  private postGameDataPart(
    conversationId: string,
    schemaRef: string,
    payload: Record<string, unknown>,
    summary: string,
    clientMsgId?: string,
  ): Promise<PostMessageResult> {
    return this.client().conversations.postMessage(conversationId, {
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

  postGameQuickChat(options: PostGameQuickChatOptions): Promise<PostMessageResult> {
    const phraseId = options.phraseId.trim();
    if (!phraseId) {
      throw new Error('game quick chat phraseId must not be empty');
    }
    return this.postGameDataPart(
      options.conversationId,
      SDKWORK_IM_GAME_QUICK_CHAT_SCHEMA,
      {
        phraseId,
        ...(options.locale?.trim() ? { locale: options.locale.trim() } : {}),
      },
      `Quick chat: ${phraseId}`,
      options.clientMsgId,
    );
  }

  postGameEmote(options: PostGameEmoteOptions): Promise<PostMessageResult> {
    const emoteId = options.emoteId.trim();
    if (!emoteId) {
      throw new Error('game emoteId must not be empty');
    }
    return this.postGameDataPart(
      options.conversationId,
      SDKWORK_IM_GAME_EMOTE_SCHEMA,
      {
        emoteId,
        ...(options.slot !== undefined ? { slot: options.slot } : {}),
      },
      `Emote: ${emoteId}`,
      options.clientMsgId,
    );
  }

  postGameSystemNotice(options: PostGameSystemNoticeOptions): Promise<PostMessageResult> {
    const text = options.text.trim();
    if (!text) {
      throw new Error('game system notice text must not be empty');
    }
    return this.postGameDataPart(
      options.conversationId,
      SDKWORK_IM_GAME_SYSTEM_NOTICE_SCHEMA,
      {
        text,
        ...(options.noticeId?.trim() ? { noticeId: options.noticeId.trim() } : {}),
      },
      `Notice: ${text}`,
      options.clientMsgId,
    );
  }

  async postRoomMessage(
    conversationId: string,
    text: string,
    clientMsgId?: string,
  ): Promise<PostMessageResult> {
    return this.client().conversations.postText(conversationId, text, {
      clientMsgId,
      summary: text,
    });
  }
}

export function createSdkworkRoomService(
  clientFactory: () => ImSdkClient = getImSdkClientWithSession,
): RoomService {
  return new SdkworkRoomService(clientFactory);
}

export const roomService = createSdkworkRoomService();
