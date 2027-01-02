import type {
  AckResponse,
  PresenceHeartbeatRequest,
  PresenceView,
  SignalTypingResult,
  TypingIndicatorListItem,
  PageInfo,
  AddConversationMemberRequest,
  BindDirectChatRequest,
  BlockUserRequest,
  CreateRtcSessionRequest,
  ContactPreferencesView,
  ContactRecommendationView,
  ContactTagView,
  ConversationAgentAssignment,
  ConversationAgentAssignments,
  CreateAgentDialogRequest,
  CreateAgentHandoffRequest,
  CreateContactRecommendationRequest,
  CreateContactTagRequest,
  CreateConversationRequest,
  CreateConversationResult,
  ConversationSummaryView,
  CreateSystemChannelRequest,
  CreateThreadConversationRequest,
  ChangeConversationMemberRoleRequest,
  ConversationMember,
  EnterRoomResponse,
  RoomDissolveResult,
  RoomView,
  UpdateRoomRequest,
  TransferConversationOwnerRequest,
  UpdateConversationAgentsRequest,
  EditMessageRequest,
  FavoriteMessageRequest,
  OpenApiUserBlockResponse,
} from '../generated/server-openapi/dist/index.js';
import type {
  ContactTagsResponse,
  ContactsResponse,
  DeleteContactTagResponse,
  DeleteMessageFavoriteResponse,
  FavoriteMessagesResponse,
  ConversationMessageListResponse,
  ConversationInboxPage,
  ListMembersResponse,
  PinnedMessagesResponse,
  SocialFriendRequestListResponse,
  SocialUserSearchResponse,
} from './openapi-compat-types.js';
import type {
  MessageFavoriteView,
  MessageFavoriteType,
  MessageInteractionSummaryView,
  MessageMutationResult,
  MessagePinMutationResult,
  PostMessageResult,
  MessageReactionMutationResult,
  MessageReactionRequest,
  PostMessageRequest,
  QueryParams,
  ReadCursorView,
  InviteRtcSessionRequest,
  IssueRtcParticipantCredentialRequest,
  PostRtcSignalRequest,
  RtcSession,
  RtcSessionMutationResponse,
  RtcSignalEvent,
  RtcParticipantCredential,
  RecallMessageRequest,
  SocialFriendRequestAcceptanceResponse,
  SocialFriendRequestMutationResponse,
  SocialFriendshipMutationResponse,
  UpdateRtcSessionRequest,
  UpdateContactPreferencesRequest,
  UpdateContactTagRequest,
  UpdateConversationPreferencesRequest,
  UpdateConversationProfileRequest,
  ConversationProfileView,
} from '../generated/server-openapi/dist/index.js';

export type { QueryParams };

export interface MessageHistoryListParams {
  cursor?: string;
  pageSize?: number;
}

export interface ImCreateRoomRequest {
  conversationId?: string | null;
  roomId: string;
  roomKind: 'live' | 'chat' | 'game';
  maxMembers?: number | null;
}

export interface ImRoomListParams {
  cursor?: string;
  pageSize?: number;
}

export interface ImRoomPage {
  items: RoomView[];
  pageInfo: {
    mode: 'cursor';
    nextCursor?: string | null;
    hasMore: boolean;
  };
}

export type ImConversationAgentAssignment = ConversationAgentAssignment;

export type ImConversationAgentAssignmentSet = Omit<ConversationAgentAssignments, 'generation'> & {
  generation: string;
};

export type ImReplaceConversationAgentAssignmentsRequest = Omit<
  UpdateConversationAgentsRequest,
  'expectedGeneration'
> & {
  expectedGeneration: string;
};

export type ImReplaceConversationAgentAssignmentsResult = ImConversationAgentAssignmentSet;

/**
 * Unwrapped page payload of the typing indicator list.
 *
 * Mirrors the generated chat API's `typing.list` return (the generator inlines
 * the envelope's `items` + `pageInfo`), so the composed boundary needs no
 * phantom wrapper type.
 */
export interface ImTypingIndicatorPage {
  items: TypingIndicatorListItem[];
  pageInfo: PageInfo;
}

export interface ImTransportClientLike {
  presence: {
    /** Publishes the current client's presence heartbeat. */
    heartbeat(body: PresenceHeartbeatRequest): Promise<PresenceView>;
    me: {
      retrieve(): Promise<PresenceView>;
    };
  };
  chat: {
    contacts: {
      list(params?: QueryParams): Promise<ContactsResponse>;
    };
    inbox: {
      list(params?: QueryParams): Promise<ConversationInboxPage>;
    };
    rooms: {
      create(body: ImCreateRoomRequest): Promise<CreateConversationResult>;
      list(params?: ImRoomListParams): Promise<ImRoomPage>;
      retrieve(roomId: string): Promise<RoomView>;
      update(roomId: string, body: UpdateRoomRequest): Promise<RoomView>;
      dissolve(roomId: string): Promise<RoomDissolveResult>;
      enter(roomId: string): Promise<EnterRoomResponse>;
      leave(roomId: string): Promise<EnterRoomResponse>;
      messages: {
        list(
          roomId: string,
          params?: MessageHistoryListParams,
        ): Promise<ConversationMessageListResponse>;
        create(roomId: string, body: PostMessageRequest): Promise<PostMessageResult>;
      };
    };
    conversations: {
      create(body: CreateConversationRequest): Promise<CreateConversationResult>;
      retrieve(conversationId: string): Promise<ConversationSummaryView>;
      typing: {
        list(conversationId: string): Promise<ImTypingIndicatorPage>;
        signal(conversationId: string): Promise<SignalTypingResult>;
      };
      agentDialogs: {
        create(body: CreateAgentDialogRequest): Promise<CreateConversationResult>;
      };
      agentHandoffs: {
        create(body: CreateAgentHandoffRequest): Promise<CreateConversationResult>;
      };
      systemChannels: {
        create(body: CreateSystemChannelRequest): Promise<CreateConversationResult>;
        publish(conversationId: string, body: PostMessageRequest): Promise<PostMessageResult>;
      };
      threads: {
        create(body: CreateThreadConversationRequest): Promise<CreateConversationResult>;
      };
      directChats: {
        bindings: {
          create(body: BindDirectChatRequest): Promise<CreateConversationResult>;
        };
      };
      members: {
        list(conversationId: string, params?: QueryParams): Promise<ListMembersResponse>;        current: {
          retrieve(conversationId: string): Promise<ConversationMember>;
        };
        add(conversationId: string, body: AddConversationMemberRequest): Promise<unknown>;
        remove(conversationId: string, body: unknown): Promise<unknown>;
        /** Transfers conversation ownership to an existing member. */
        transferOwner(
          conversationId: string,
          body: TransferConversationOwnerRequest,
        ): Promise<ConversationMember>;
        /** Changes a member's role (`owner` | `admin` | `member` | `guest`). */
        changeRole(
          conversationId: string,
          body: ChangeConversationMemberRoleRequest,
        ): Promise<ConversationMember>;
        leave(conversationId: string): Promise<unknown>;
        acceptInvitation(conversationId: string): Promise<import('../generated/server-openapi/dist/index.js').ConversationMember>;
      };
      agents: {
        retrieve(conversationId: string): Promise<ConversationAgentAssignments>;
        update(
          conversationId: string,
          body: UpdateConversationAgentsRequest,
        ): Promise<ConversationAgentAssignments>;
      };
      messages: {
        list(
          conversationId: string,
          params?: MessageHistoryListParams,
        ): Promise<ConversationMessageListResponse>;
        create(conversationId: string, body: PostMessageRequest): Promise<PostMessageResult>;
        interactionSummary: {
          retrieve(conversationId: string, messageId: string): Promise<MessageInteractionSummaryView>;
        };
      };
      pins: {
        list(conversationId: string): Promise<PinnedMessagesResponse>;
      };
      preferences: {
        retrieve(conversationId: string): Promise<import('../generated/server-openapi/dist/index.js').ConversationPreferencesView>;
        update(conversationId: string, body: UpdateConversationPreferencesRequest): Promise<import('../generated/server-openapi/dist/index.js').ConversationPreferencesView>;
      };
      profile: {
        retrieve(conversationId: string): Promise<ConversationProfileView>;
        update(conversationId: string, body: UpdateConversationProfileRequest): Promise<ConversationProfileView>;
      };
      readCursor: {
        update(conversationId: string, body: { readSeq: string }): Promise<ReadCursorView>;
      };
    };
    messages: {
      edit(messageId: string, body: EditMessageRequest): Promise<MessageMutationResult>;
      recall(messageId: string, body?: RecallMessageRequest): Promise<MessageMutationResult>;
      search(
        params: import('./messages-module.js').MessageSearchParams,
      ): Promise<import('./messages-module.js').MessageSearchPage>;
      reactions: {
        create(messageId: string, body: MessageReactionRequest): Promise<MessageReactionMutationResult>;
        remove(messageId: string, body: MessageReactionRequest): Promise<MessageReactionMutationResult>;
      };
      pin(messageId: string): Promise<MessagePinMutationResult>;
      unpin(messageId: string): Promise<MessagePinMutationResult>;
      visibility: {
        delete(messageId: string): Promise<void>;
      };
      favorites: {
        list(params?: QueryParams & { favoriteType?: MessageFavoriteType }): Promise<FavoriteMessagesResponse>;
        create(messageId: string, body: FavoriteMessageRequest): Promise<MessageFavoriteView>;
        delete(favoriteId: string): Promise<DeleteMessageFavoriteResponse>;
      };
    };
    me: {
      welcome: {
        ensure(): Promise<import('../generated/server-openapi/dist/index.js').WelcomeEnsureView>;
      };
    };
  };
  calls: {
    sessions: {
      create(body: CreateRtcSessionRequest): Promise<RtcSessionMutationResponse>;
      retrieve(rtcSessionId: string): Promise<RtcSession>;
      invite(rtcSessionId: string, body: InviteRtcSessionRequest): Promise<RtcSessionMutationResponse>;
      accept(rtcSessionId: string, body: UpdateRtcSessionRequest): Promise<RtcSessionMutationResponse>;
      reject(rtcSessionId: string, body: UpdateRtcSessionRequest): Promise<RtcSessionMutationResponse>;
      end(rtcSessionId: string, body: UpdateRtcSessionRequest): Promise<RtcSessionMutationResponse>;
      signals: {
        create(rtcSessionId: string, body: PostRtcSignalRequest): Promise<RtcSignalEvent>;
        list(
          rtcSessionId: string,
          query?: { afterSignalSeq?: string; pageSize?: number; cursor?: string },
        ): Promise<{ items: RtcSignalEvent[]; pageInfo: { mode: string; hasMore?: boolean; nextCursor?: string | null } }>;
      };
      credentials: {
        create(rtcSessionId: string, body: IssueRtcParticipantCredentialRequest): Promise<RtcParticipantCredential>;
        refresh(rtcSessionId: string, body: IssueRtcParticipantCredentialRequest): Promise<RtcParticipantCredential>;
      };
    };
  };
  social: {
    users: {
      list(params?: { q?: string; pageSize?: number; cursor?: string; }): Promise<SocialUserSearchResponse>;
    };
    friendRequests: {
      list(params?: QueryParams & { direction?: string; status?: string }): Promise<SocialFriendRequestListResponse>;
      create(body: { targetUserId: string; requestMessage?: string }): Promise<SocialFriendRequestMutationResponse>;
      accept(requestId: string): Promise<SocialFriendRequestAcceptanceResponse>;
      decline(requestId: string): Promise<SocialFriendRequestMutationResponse>;
      cancel(requestId: string): Promise<SocialFriendRequestMutationResponse>;
      pendingCount(): Promise<{ count: number }>;
    };
    friendships: {
      remove(friendshipId: string): Promise<SocialFriendshipMutationResponse>;
    };
    userBlocks: {
      create(body: BlockUserRequest): Promise<OpenApiUserBlockResponse>;
      delete(blockId: string): Promise<void>;
    };
    contacts: {
      list(params?: QueryParams): Promise<ContactsResponse>;
      preferences: {
        retrieve(targetUserId: string): Promise<ContactPreferencesView>;
        update(targetUserId: string, body: UpdateContactPreferencesRequest): Promise<ContactPreferencesView>;
      };
      tags: {
        list(params?: QueryParams): Promise<ContactTagsResponse>;
        create(body: CreateContactTagRequest): Promise<ContactTagView>;
        update(
          tagId: string,
          body: UpdateContactTagRequest,
        ): Promise<ContactTagView>;
        delete(tagId: string): Promise<DeleteContactTagResponse>;
      };
      recommendations: {
        create(
          targetUserId: string,
          body: CreateContactRecommendationRequest,
        ): Promise<ContactRecommendationView>;
      };
    };
  };
  setApiKey?(apiKey: string): unknown;
  setAuthToken?(token: string): unknown;
  setAccessToken?(token: string): unknown;
  setTokenManager?(manager: unknown): unknown;
}

export type TransportAckResponse = AckResponse;
