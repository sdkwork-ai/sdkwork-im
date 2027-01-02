import Foundation

public struct AckResponse: Codable {
    public let ok: Bool?


    public init(ok: Bool? = nil) {
        self.ok = ok
    }
}

public struct PresenceHeartbeatRequest: Codable {
    public let deviceId: String?


    public init(deviceId: String? = nil) {
        self.deviceId = deviceId
    }
}

public struct PresenceView: Codable {
    public let tenantId: String?
    public let principalId: String?
    public let principalKind: String?
    public let deviceId: String?
    public let status: String?
    public let updatedAt: String?


    public init(tenantId: String? = nil, principalId: String? = nil, principalKind: String? = nil, deviceId: String? = nil, status: String? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.principalId = principalId
        self.principalKind = principalKind
        self.deviceId = deviceId
        self.status = status
        self.updatedAt = updatedAt
    }
}

public struct RealtimeSubscriptionSyncRequest: Codable {
    public let deviceId: String?
    public let conversations: [String]?
    public let items: [RealtimeSubscriptionItemInput]?


    public init(deviceId: String? = nil, conversations: [String]? = nil, items: [RealtimeSubscriptionItemInput]? = nil) {
        self.deviceId = deviceId
        self.conversations = conversations
        self.items = items
    }
}

public struct RealtimeSubscriptionItemInput: Codable {
    public let scopeType: String?
    public let scopeId: String?
    public let eventTypes: [String]?


    public init(scopeType: String? = nil, scopeId: String? = nil, eventTypes: [String]? = nil) {
        self.scopeType = scopeType
        self.scopeId = scopeId
        self.eventTypes = eventTypes
    }
}

public struct RealtimeSubscriptionSyncResponse: Codable {
    public let subscriptions: [String]?


    public init(subscriptions: [String]? = nil) {
        self.subscriptions = subscriptions
    }
}

public struct RealtimeEventAckRequest: Codable {
    public let eventIds: [String]?


    public init(eventIds: [String]? = nil) {
        self.eventIds = eventIds
    }
}

public struct RealtimeEventView: Codable {
    public let eventId: String?
    public let scope: String?
    public let scopeId: String?
    public let eventType: String?
    public let payload: String?
    public let occurredAt: String?


    public init(eventId: String? = nil, scope: String? = nil, scopeId: String? = nil, eventType: String? = nil, payload: String? = nil, occurredAt: String? = nil) {
        self.eventId = eventId
        self.scope = scope
        self.scopeId = scopeId
        self.eventType = eventType
        self.payload = payload
        self.occurredAt = occurredAt
    }
}

public struct RtcSession: Codable {
    public let tenantId: String?
    public let rtcSessionId: String?
    public let conversationId: String?
    public let initiatorId: String?
    public let initiatorKind: String?
    public let providerPluginId: String?
    public let providerSessionId: String?
    public let accessEndpoint: String?
    public let providerRegion: String?
    public let rtcMode: String?
    public let state: String?
    public let signalingStreamId: String?
    public let artifactMessageId: String?
    public let startedAt: String?
    public let endedAt: String?


    public init(tenantId: String? = nil, rtcSessionId: String? = nil, conversationId: String? = nil, initiatorId: String? = nil, initiatorKind: String? = nil, providerPluginId: String? = nil, providerSessionId: String? = nil, accessEndpoint: String? = nil, providerRegion: String? = nil, rtcMode: String? = nil, state: String? = nil, signalingStreamId: String? = nil, artifactMessageId: String? = nil, startedAt: String? = nil, endedAt: String? = nil) {
        self.tenantId = tenantId
        self.rtcSessionId = rtcSessionId
        self.conversationId = conversationId
        self.initiatorId = initiatorId
        self.initiatorKind = initiatorKind
        self.providerPluginId = providerPluginId
        self.providerSessionId = providerSessionId
        self.accessEndpoint = accessEndpoint
        self.providerRegion = providerRegion
        self.rtcMode = rtcMode
        self.state = state
        self.signalingStreamId = signalingStreamId
        self.artifactMessageId = artifactMessageId
        self.startedAt = startedAt
        self.endedAt = endedAt
    }
}

public struct CreateRtcSessionRequest: Codable {
    public let rtcSessionId: String?
    public let conversationId: String?
    public let rtcMode: String?


    public init(rtcSessionId: String? = nil, conversationId: String? = nil, rtcMode: String? = nil) {
        self.rtcSessionId = rtcSessionId
        self.conversationId = conversationId
        self.rtcMode = rtcMode
    }
}

public struct InviteRtcSessionRequest: Codable {
    public let signalingStreamId: String?


    public init(signalingStreamId: String? = nil) {
        self.signalingStreamId = signalingStreamId
    }
}

public struct UpdateRtcSessionRequest: Codable {
    public let artifactMessageId: String?


    public init(artifactMessageId: String? = nil) {
        self.artifactMessageId = artifactMessageId
    }
}

public struct PostRtcSignalRequest: Codable {
    public let signalType: String?
    public let schemaRef: String?
    public let payload: String?
    public let signalingStreamId: String?


    public init(signalType: String? = nil, schemaRef: String? = nil, payload: String? = nil, signalingStreamId: String? = nil) {
        self.signalType = signalType
        self.schemaRef = schemaRef
        self.payload = payload
        self.signalingStreamId = signalingStreamId
    }
}

public struct IssueRtcParticipantCredentialRequest: Codable {
    public let participantId: String?


    public init(participantId: String? = nil) {
        self.participantId = participantId
    }
}

public struct RtcSessionMutationResponse: Codable {
    public let tenantId: String?
    public let rtcSessionId: String?
    public let conversationId: String?
    public let initiatorId: String?
    public let initiatorKind: String?
    public let providerPluginId: String?
    public let providerSessionId: String?
    public let accessEndpoint: String?
    public let providerRegion: String?
    public let rtcMode: String?
    public let state: String?
    public let signalingStreamId: String?
    public let artifactMessageId: String?
    public let startedAt: String?
    public let endedAt: String?
    public let requestKey: String?
    public let deliveryStatus: String?
    public let proofVersion: String?


    public init(tenantId: String? = nil, rtcSessionId: String? = nil, conversationId: String? = nil, initiatorId: String? = nil, initiatorKind: String? = nil, providerPluginId: String? = nil, providerSessionId: String? = nil, accessEndpoint: String? = nil, providerRegion: String? = nil, rtcMode: String? = nil, state: String? = nil, signalingStreamId: String? = nil, artifactMessageId: String? = nil, startedAt: String? = nil, endedAt: String? = nil, requestKey: String? = nil, deliveryStatus: String? = nil, proofVersion: String? = nil) {
        self.tenantId = tenantId
        self.rtcSessionId = rtcSessionId
        self.conversationId = conversationId
        self.initiatorId = initiatorId
        self.initiatorKind = initiatorKind
        self.providerPluginId = providerPluginId
        self.providerSessionId = providerSessionId
        self.accessEndpoint = accessEndpoint
        self.providerRegion = providerRegion
        self.rtcMode = rtcMode
        self.state = state
        self.signalingStreamId = signalingStreamId
        self.artifactMessageId = artifactMessageId
        self.startedAt = startedAt
        self.endedAt = endedAt
        self.requestKey = requestKey
        self.deliveryStatus = deliveryStatus
        self.proofVersion = proofVersion
    }
}

public struct RtcSignalSender: Codable {
    public let id: String?
    public let kind: String?
    public let memberId: String?
    public let deviceId: String?
    public let sessionId: String?
    public let metadata: [String: Any]?


    public init(id: String? = nil, kind: String? = nil, memberId: String? = nil, deviceId: String? = nil, sessionId: String? = nil, metadata: [String: Any]? = nil) {
        self.id = id
        self.kind = kind
        self.memberId = memberId
        self.deviceId = deviceId
        self.sessionId = sessionId
        self.metadata = metadata
    }
}

public struct RtcSignalEvent: Codable {
    public let tenantId: String?
    public let rtcSessionId: String?
    public let signalSeq: String?
    public let conversationId: String?
    public let rtcMode: String?
    public let signalType: String?
    public let schemaRef: String?
    public let payload: String?
    public let sender: RtcSignalSender?
    public let signalingStreamId: String?
    public let occurredAt: String?


    public init(tenantId: String? = nil, rtcSessionId: String? = nil, signalSeq: String? = nil, conversationId: String? = nil, rtcMode: String? = nil, signalType: String? = nil, schemaRef: String? = nil, payload: String? = nil, sender: RtcSignalSender? = nil, signalingStreamId: String? = nil, occurredAt: String? = nil) {
        self.tenantId = tenantId
        self.rtcSessionId = rtcSessionId
        self.signalSeq = signalSeq
        self.conversationId = conversationId
        self.rtcMode = rtcMode
        self.signalType = signalType
        self.schemaRef = schemaRef
        self.payload = payload
        self.sender = sender
        self.signalingStreamId = signalingStreamId
        self.occurredAt = occurredAt
    }
}

public struct RtcParticipantCredential: Codable {
    public let tenantId: String?
    public let rtcSessionId: String?
    public let participantId: String?
    public let credential: String?
    public let expiresAt: String?


    public init(tenantId: String? = nil, rtcSessionId: String? = nil, participantId: String? = nil, credential: String? = nil, expiresAt: String? = nil) {
        self.tenantId = tenantId
        self.rtcSessionId = rtcSessionId
        self.participantId = participantId
        self.credential = credential
        self.expiresAt = expiresAt
    }
}

public struct Sender: Codable {
    public let id: String?
    public let kind: String?
    public let principalId: String?
    public let principalKind: String?
    public let displayName: String?
    public let avatarUrl: String?


    public init(id: String? = nil, kind: String? = nil, principalId: String? = nil, principalKind: String? = nil, displayName: String? = nil, avatarUrl: String? = nil) {
        self.id = id
        self.kind = kind
        self.principalId = principalId
        self.principalKind = principalKind
        self.displayName = displayName
        self.avatarUrl = avatarUrl
    }
}

public struct MessageReplyReference: Codable {
    public let messageId: String?
    public let senderDisplayName: String?
    public let contentPreview: String?


    public init(messageId: String? = nil, senderDisplayName: String? = nil, contentPreview: String? = nil) {
        self.messageId = messageId
        self.senderDisplayName = senderDisplayName
        self.contentPreview = contentPreview
    }
}

public struct DriveReference: Codable {
    public let driveUri: String?
    public let spaceId: String?
    public let nodeId: String?
    public let nodeVersion: String?


    public init(driveUri: String? = nil, spaceId: String? = nil, nodeId: String? = nil, nodeVersion: String? = nil) {
        self.driveUri = driveUri
        self.spaceId = spaceId
        self.nodeId = nodeId
        self.nodeVersion = nodeVersion
    }
}

public struct MediaResource: Codable {
    public let id: String?
    public let kind: String?
    public let mediaKind: String?
    public let source: String?
    public let uri: String?
    public let publicUrl: String?
    public let url: String?
    public let name: String?
    public let title: String?
    public let fileName: String?
    public let mimeType: String?
    public let size: String?
    public let sizeBytes: String?
    public let fileSize: String?
    public let durationSeconds: Int?
    public let poster: MediaResource?
    public let thumbnails: [MediaResource]?


    public init(id: String? = nil, kind: String? = nil, mediaKind: String? = nil, source: String? = nil, uri: String? = nil, publicUrl: String? = nil, url: String? = nil, name: String? = nil, title: String? = nil, fileName: String? = nil, mimeType: String? = nil, size: String? = nil, sizeBytes: String? = nil, fileSize: String? = nil, durationSeconds: Int? = nil, poster: MediaResource? = nil, thumbnails: [MediaResource]? = nil) {
        self.id = id
        self.kind = kind
        self.mediaKind = mediaKind
        self.source = source
        self.uri = uri
        self.publicUrl = publicUrl
        self.url = url
        self.name = name
        self.title = title
        self.fileName = fileName
        self.mimeType = mimeType
        self.size = size
        self.sizeBytes = sizeBytes
        self.fileSize = fileSize
        self.durationSeconds = durationSeconds
        self.poster = poster
        self.thumbnails = thumbnails
    }
}

public enum ContentPart: Codable {
    case text(TextContentPart)
    case data(DataContentPart)
    case media(MediaContentPart)
    case mention(MentionContentPart)
    case signal(SignalContentPart)
    case streamRef(StreamRefContentPart)

    private enum CodingKeys: String, CodingKey {
        case kind = "kind"
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let kind = try container.decode(String.self, forKey: .kind)
        switch kind {
        case "text": self = .text(try TextContentPart(from: decoder))
        case "data": self = .data(try DataContentPart(from: decoder))
        case "media": self = .media(try MediaContentPart(from: decoder))
        case "mention": self = .mention(try MentionContentPart(from: decoder))
        case "signal": self = .signal(try SignalContentPart(from: decoder))
        case "stream_ref": self = .streamRef(try StreamRefContentPart(from: decoder))
        default:
            throw DecodingError.dataCorruptedError(forKey: .kind, in: container, debugDescription: "Unknown kind discriminator: \(kind)")
        }
    }

    public func encode(to encoder: Encoder) throws {
        switch self {
        case .text(let value): try value.encode(to: encoder)
        case .data(let value): try value.encode(to: encoder)
        case .media(let value): try value.encode(to: encoder)
        case .mention(let value): try value.encode(to: encoder)
        case .signal(let value): try value.encode(to: encoder)
        case .streamRef(let value): try value.encode(to: encoder)
        }
    }
}

public struct MessageBody: Codable {
    public let text: String?
    public let parts: [ContentPart]?
    public let replyTo: MessageReplyReference?
    public let renderHints: [String: Any]?
    public let summary: String?
    public let metadata: [String: Any]?


    public init(text: String? = nil, parts: [ContentPart]? = nil, replyTo: MessageReplyReference? = nil, renderHints: [String: Any]? = nil, summary: String? = nil, metadata: [String: Any]? = nil) {
        self.text = text
        self.parts = parts
        self.replyTo = replyTo
        self.renderHints = renderHints
        self.summary = summary
        self.metadata = metadata
    }
}

public struct ConversationMessageEntry: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let messageId: String?
    public let messageSeq: String?
    public let summary: String?
    public let sender: Sender?
    public let body: MessageBody?
    public let messageType: String?
    public let deliveryMode: String?
    public let clientMsgId: String?
    public let streamSessionId: String?
    public let rtcSessionId: String?
    public let occurredAt: String?
    public let committedAt: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, messageId: String? = nil, messageSeq: String? = nil, summary: String? = nil, sender: Sender? = nil, body: MessageBody? = nil, messageType: String? = nil, deliveryMode: String? = nil, clientMsgId: String? = nil, streamSessionId: String? = nil, rtcSessionId: String? = nil, occurredAt: String? = nil, committedAt: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.messageId = messageId
        self.messageSeq = messageSeq
        self.summary = summary
        self.sender = sender
        self.body = body
        self.messageType = messageType
        self.deliveryMode = deliveryMode
        self.clientMsgId = clientMsgId
        self.streamSessionId = streamSessionId
        self.rtcSessionId = rtcSessionId
        self.occurredAt = occurredAt
        self.committedAt = committedAt
    }
}

public struct ConversationMessageListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessageSearchHit: Codable {
    public let conversationId: String?
    public let messageId: String?
    public let messageSeq: String?


    public init(conversationId: String? = nil, messageId: String? = nil, messageSeq: String? = nil) {
        self.conversationId = conversationId
        self.messageId = messageId
        self.messageSeq = messageSeq
    }
}

public struct MessageSearchResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct PostMessageRequest: Codable {
    public let text: String?
    public let parts: [ContentPart]?
    public let replyTo: MessageReplyReference?
    public let clientMsgId: String?
    public let summary: String?
    public let renderHints: [String: Any]?


    public init(text: String? = nil, parts: [ContentPart]? = nil, replyTo: MessageReplyReference? = nil, clientMsgId: String? = nil, summary: String? = nil, renderHints: [String: Any]? = nil) {
        self.text = text
        self.parts = parts
        self.replyTo = replyTo
        self.clientMsgId = clientMsgId
        self.summary = summary
        self.renderHints = renderHints
    }
}

public struct EditMessageRequest: Codable {
    public let text: String?
    public let parts: [ContentPart]?
    public let replyTo: MessageReplyReference?
    public let summary: String?
    public let renderHints: [String: Any]?
    public let idempotencyKey: String?


    public init(text: String? = nil, parts: [ContentPart]? = nil, replyTo: MessageReplyReference? = nil, summary: String? = nil, renderHints: [String: Any]? = nil, idempotencyKey: String? = nil) {
        self.text = text
        self.parts = parts
        self.replyTo = replyTo
        self.summary = summary
        self.renderHints = renderHints
        self.idempotencyKey = idempotencyKey
    }
}

public struct RecallMessageRequest: Codable {
    public let idempotencyKey: String?


    public init(idempotencyKey: String? = nil) {
        self.idempotencyKey = idempotencyKey
    }
}

public struct WelcomeEnsureView: Codable {
    public let status: String?
    public let conversationId: String?
    public let messageId: String?
    public let messageSeq: String?


    public init(status: String? = nil, conversationId: String? = nil, messageId: String? = nil, messageSeq: String? = nil) {
        self.status = status
        self.conversationId = conversationId
        self.messageId = messageId
        self.messageSeq = messageSeq
    }
}

public struct PostMessageResult: Codable {
    public let messageId: String?
    public let messageSeq: String?
    public let eventId: String?
    public let requestKey: String?
    public let deliveryStatus: String?
    public let proofVersion: String?


    public init(messageId: String? = nil, messageSeq: String? = nil, eventId: String? = nil, requestKey: String? = nil, deliveryStatus: String? = nil, proofVersion: String? = nil) {
        self.messageId = messageId
        self.messageSeq = messageSeq
        self.eventId = eventId
        self.requestKey = requestKey
        self.deliveryStatus = deliveryStatus
        self.proofVersion = proofVersion
    }
}

public struct MessageMutationResult: Codable {
    public let conversationId: String?
    public let messageId: String?
    public let messageSeq: String?
    public let eventId: String?


    public init(conversationId: String? = nil, messageId: String? = nil, messageSeq: String? = nil, eventId: String? = nil) {
        self.conversationId = conversationId
        self.messageId = messageId
        self.messageSeq = messageSeq
        self.eventId = eventId
    }
}

public struct MessageReactionRequest: Codable {
    public let reactionKey: String?


    public init(reactionKey: String? = nil) {
        self.reactionKey = reactionKey
    }
}

public struct MessageReactionCountView: Codable {
    public let reactionKey: String?
    public let count: Int?


    public init(reactionKey: String? = nil, count: Int? = nil) {
        self.reactionKey = reactionKey
        self.count = count
    }
}

public struct InteractionActorView: Codable {
    public let id: String?
    public let kind: String?


    public init(id: String? = nil, kind: String? = nil) {
        self.id = id
        self.kind = kind
    }
}

public struct MessagePinView: Codable {
    public let pinnedBy: InteractionActorView?
    public let pinnedAt: String?


    public init(pinnedBy: InteractionActorView? = nil, pinnedAt: String? = nil) {
        self.pinnedBy = pinnedBy
        self.pinnedAt = pinnedAt
    }
}

public struct MessageInteractionSummaryView: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let messageId: String?
    public let messageSeq: String?
    public let totalReactionCount: Int?
    public let reactionCounts: [MessageReactionCountView]?
    public let pin: MessagePinView?


    public init(tenantId: String? = nil, conversationId: String? = nil, messageId: String? = nil, messageSeq: String? = nil, totalReactionCount: Int? = nil, reactionCounts: [MessageReactionCountView]? = nil, pin: MessagePinView? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.messageId = messageId
        self.messageSeq = messageSeq
        self.totalReactionCount = totalReactionCount
        self.reactionCounts = reactionCounts
        self.pin = pin
    }
}

public struct MessageReactionMutationResult: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let messageId: String?
    public let reactionKey: String?
    public let count: Int?
    public let updatedAt: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, messageId: String? = nil, reactionKey: String? = nil, count: Int? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.messageId = messageId
        self.reactionKey = reactionKey
        self.count = count
        self.updatedAt = updatedAt
    }
}

public struct MessagePinMutationResult: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let messageId: String?
    public let isPinned: Bool?
    public let updatedAt: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, messageId: String? = nil, isPinned: Bool? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.messageId = messageId
        self.isPinned = isPinned
        self.updatedAt = updatedAt
    }
}

public struct FavoriteMessageRequest: Codable {
    public let conversationId: String?
    public let favoriteType: String?
    public let title: String?
    public let contentPreview: String?
    public let sourceDisplayName: String?


    public init(conversationId: String? = nil, favoriteType: String? = nil, title: String? = nil, contentPreview: String? = nil, sourceDisplayName: String? = nil) {
        self.conversationId = conversationId
        self.favoriteType = favoriteType
        self.title = title
        self.contentPreview = contentPreview
        self.sourceDisplayName = sourceDisplayName
    }
}

public struct MessageFavoriteView: Codable {
    public let tenantId: String?
    public let principalKind: String?
    public let principalId: String?
    public let favoriteId: String?
    public let favoriteType: String?
    public let conversationId: String?
    public let messageId: String?
    public let messageSeq: String?
    public let title: String?
    public let contentPreview: String?
    public let sourceDisplayName: String?
    public let favoritedAt: String?


    public init(tenantId: String? = nil, principalKind: String? = nil, principalId: String? = nil, favoriteId: String? = nil, favoriteType: String? = nil, conversationId: String? = nil, messageId: String? = nil, messageSeq: String? = nil, title: String? = nil, contentPreview: String? = nil, sourceDisplayName: String? = nil, favoritedAt: String? = nil) {
        self.tenantId = tenantId
        self.principalKind = principalKind
        self.principalId = principalId
        self.favoriteId = favoriteId
        self.favoriteType = favoriteType
        self.conversationId = conversationId
        self.messageId = messageId
        self.messageSeq = messageSeq
        self.title = title
        self.contentPreview = contentPreview
        self.sourceDisplayName = sourceDisplayName
        self.favoritedAt = favoritedAt
    }
}

public struct ConversationPreferencesView: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let principalKind: String?
    public let principalId: String?
    public let isPinned: Bool?
    public let isMuted: Bool?
    public let isMarkedUnread: Bool?
    public let isHidden: Bool?
    public let updatedAt: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, principalKind: String? = nil, principalId: String? = nil, isPinned: Bool? = nil, isMuted: Bool? = nil, isMarkedUnread: Bool? = nil, isHidden: Bool? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.principalKind = principalKind
        self.principalId = principalId
        self.isPinned = isPinned
        self.isMuted = isMuted
        self.isMarkedUnread = isMarkedUnread
        self.isHidden = isHidden
        self.updatedAt = updatedAt
    }
}

public struct UpdateConversationPreferencesRequest: Codable {
    public let isPinned: Bool?
    public let isMuted: Bool?
    public let isMarkedUnread: Bool?
    public let isHidden: Bool?


    public init(isPinned: Bool? = nil, isMuted: Bool? = nil, isMarkedUnread: Bool? = nil, isHidden: Bool? = nil) {
        self.isPinned = isPinned
        self.isMuted = isMuted
        self.isMarkedUnread = isMarkedUnread
        self.isHidden = isHidden
    }
}

public struct ConversationProfileView: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let displayName: String?
    public let avatarUrl: String?
    public let notice: String?
    public let updatedAt: String?
    public let updatedByPrincipalKind: String?
    public let updatedByPrincipalId: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, displayName: String? = nil, avatarUrl: String? = nil, notice: String? = nil, updatedAt: String? = nil, updatedByPrincipalKind: String? = nil, updatedByPrincipalId: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.displayName = displayName
        self.avatarUrl = avatarUrl
        self.notice = notice
        self.updatedAt = updatedAt
        self.updatedByPrincipalKind = updatedByPrincipalKind
        self.updatedByPrincipalId = updatedByPrincipalId
    }
}

public struct UpdateConversationProfileRequest: Codable {
    public let displayName: String?
    public let avatarUrl: String?
    public let notice: String?


    public init(displayName: String? = nil, avatarUrl: String? = nil, notice: String? = nil) {
        self.displayName = displayName
        self.avatarUrl = avatarUrl
        self.notice = notice
    }
}

public struct ConversationSummaryView: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let messageCount: Int?
    public let lastMessageSeq: String?
    public let lastSummary: String?
    public let lastMessageAt: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, messageCount: Int? = nil, lastMessageSeq: String? = nil, lastSummary: String? = nil, lastMessageAt: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.messageCount = messageCount
        self.lastMessageSeq = lastMessageSeq
        self.lastSummary = lastSummary
        self.lastMessageAt = lastMessageAt
    }
}

public struct ConversationInboxPeerView: Codable {
    public let principalKind: String?
    public let principalId: String?
    public let userId: String?
    public let chatId: String?
    public let displayName: String?
    public let avatarUrl: String?
    public let relationshipState: String?


    public init(principalKind: String? = nil, principalId: String? = nil, userId: String? = nil, chatId: String? = nil, displayName: String? = nil, avatarUrl: String? = nil, relationshipState: String? = nil) {
        self.principalKind = principalKind
        self.principalId = principalId
        self.userId = userId
        self.chatId = chatId
        self.displayName = displayName
        self.avatarUrl = avatarUrl
        self.relationshipState = relationshipState
    }
}

public struct ConversationInboxPreferencesView: Codable {
    public let isPinned: Bool?
    public let isMuted: Bool?
    public let isMarkedUnread: Bool?
    public let isHidden: Bool?


    public init(isPinned: Bool? = nil, isMuted: Bool? = nil, isMarkedUnread: Bool? = nil, isHidden: Bool? = nil) {
        self.isPinned = isPinned
        self.isMuted = isMuted
        self.isMarkedUnread = isMarkedUnread
        self.isHidden = isHidden
    }
}

public struct ConversationInboxEntry: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let agentHandoff: Bool?
    public let conversationType: String?
    public let displayName: String?
    public let avatarUrl: String?
    public let displaySource: String?
    public let peer: ConversationInboxPeerView?
    public let preferences: ConversationInboxPreferencesView?
    public let lastActivityAt: String?
    public let lastMessageId: String?
    public let lastSenderId: String?
    public let messageCount: Int?
    public let lastMessageSeq: String?
    public let lastSummary: String?
    public let lastMessageAt: String?
    public let unreadCount: Int?


    public init(tenantId: String? = nil, conversationId: String? = nil, agentHandoff: Bool? = nil, conversationType: String? = nil, displayName: String? = nil, avatarUrl: String? = nil, displaySource: String? = nil, peer: ConversationInboxPeerView? = nil, preferences: ConversationInboxPreferencesView? = nil, lastActivityAt: String? = nil, lastMessageId: String? = nil, lastSenderId: String? = nil, messageCount: Int? = nil, lastMessageSeq: String? = nil, lastSummary: String? = nil, lastMessageAt: String? = nil, unreadCount: Int? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.agentHandoff = agentHandoff
        self.conversationType = conversationType
        self.displayName = displayName
        self.avatarUrl = avatarUrl
        self.displaySource = displaySource
        self.peer = peer
        self.preferences = preferences
        self.lastActivityAt = lastActivityAt
        self.lastMessageId = lastMessageId
        self.lastSenderId = lastSenderId
        self.messageCount = messageCount
        self.lastMessageSeq = lastMessageSeq
        self.lastSummary = lastSummary
        self.lastMessageAt = lastMessageAt
        self.unreadCount = unreadCount
    }
}

public struct ContactView: Codable {
    public let tenantId: String?
    public let ownerUserId: String?
    public let targetUserId: String?
    public let displayName: String?
    public let avatarUrl: String?
    public let chatId: String?
    public let contactType: String?
    public let relationshipState: String?
    public let friendshipId: String?
    public let directChatId: String?
    public let conversationId: String?
    public let establishedAt: String?
    public let lastInteractionAt: String?
    public let isStarred: Bool?
    public let isBlocked: Bool?
    public let remark: String?
    public let updatedAt: String?


    public init(tenantId: String? = nil, ownerUserId: String? = nil, targetUserId: String? = nil, displayName: String? = nil, avatarUrl: String? = nil, chatId: String? = nil, contactType: String? = nil, relationshipState: String? = nil, friendshipId: String? = nil, directChatId: String? = nil, conversationId: String? = nil, establishedAt: String? = nil, lastInteractionAt: String? = nil, isStarred: Bool? = nil, isBlocked: Bool? = nil, remark: String? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.ownerUserId = ownerUserId
        self.targetUserId = targetUserId
        self.displayName = displayName
        self.avatarUrl = avatarUrl
        self.chatId = chatId
        self.contactType = contactType
        self.relationshipState = relationshipState
        self.friendshipId = friendshipId
        self.directChatId = directChatId
        self.conversationId = conversationId
        self.establishedAt = establishedAt
        self.lastInteractionAt = lastInteractionAt
        self.isStarred = isStarred
        self.isBlocked = isBlocked
        self.remark = remark
        self.updatedAt = updatedAt
    }
}

public struct ContactPreferencesView: Codable {
    public let tenantId: String?
    public let ownerUserId: String?
    public let targetUserId: String?
    public let isStarred: Bool?
    public let remark: String?
    public let isBlocked: Bool?
    public let updatedAt: String?


    public init(tenantId: String? = nil, ownerUserId: String? = nil, targetUserId: String? = nil, isStarred: Bool? = nil, remark: String? = nil, isBlocked: Bool? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.ownerUserId = ownerUserId
        self.targetUserId = targetUserId
        self.isStarred = isStarred
        self.remark = remark
        self.isBlocked = isBlocked
        self.updatedAt = updatedAt
    }
}

public struct UpdateContactPreferencesRequest: Codable {
    public let isStarred: Bool?
    public let remark: String?
    public let isBlocked: Bool?


    public init(isStarred: Bool? = nil, remark: String? = nil, isBlocked: Bool? = nil) {
        self.isStarred = isStarred
        self.remark = remark
        self.isBlocked = isBlocked
    }
}

public struct ContactTagView: Codable {
    public let tenantId: String?
    public let ownerUserId: String?
    public let tagId: String?
    public let name: String?
    public let color: String?
    public let count: Int?
    public let bg: String?
    public let border: String?
    public let createdAt: String?
    public let updatedAt: String?


    public init(tenantId: String? = nil, ownerUserId: String? = nil, tagId: String? = nil, name: String? = nil, color: String? = nil, count: Int? = nil, bg: String? = nil, border: String? = nil, createdAt: String? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.ownerUserId = ownerUserId
        self.tagId = tagId
        self.name = name
        self.color = color
        self.count = count
        self.bg = bg
        self.border = border
        self.createdAt = createdAt
        self.updatedAt = updatedAt
    }
}

public struct CreateContactTagRequest: Codable {
    public let name: String?
    public let color: String?
    public let count: Int?
    public let bg: String?
    public let border: String?


    public init(name: String? = nil, color: String? = nil, count: Int? = nil, bg: String? = nil, border: String? = nil) {
        self.name = name
        self.color = color
        self.count = count
        self.bg = bg
        self.border = border
    }
}

public struct UpdateContactTagRequest: Codable {
    public let name: String?
    public let color: String?
    public let count: Int?
    public let bg: String?
    public let border: String?


    public init(name: String? = nil, color: String? = nil, count: Int? = nil, bg: String? = nil, border: String? = nil) {
        self.name = name
        self.color = color
        self.count = count
        self.bg = bg
        self.border = border
    }
}

public struct ContactRecommendationView: Codable {
    public let tenantId: String?
    public let ownerUserId: String?
    public let targetUserId: String?
    public let recommendationId: String?
    public let targetConversationId: String?
    public let createdAt: String?


    public init(tenantId: String? = nil, ownerUserId: String? = nil, targetUserId: String? = nil, recommendationId: String? = nil, targetConversationId: String? = nil, createdAt: String? = nil) {
        self.tenantId = tenantId
        self.ownerUserId = ownerUserId
        self.targetUserId = targetUserId
        self.recommendationId = recommendationId
        self.targetConversationId = targetConversationId
        self.createdAt = createdAt
    }
}

public struct CreateContactRecommendationRequest: Codable {
    public let targetConversationId: String?


    public init(targetConversationId: String? = nil) {
        self.targetConversationId = targetConversationId
    }
}

public struct BlockUserRequest: Codable {
    public let blockedUserId: String?
    public let scope: String?
    public let directChatId: String?
    public let expiresAt: String?


    public init(blockedUserId: String? = nil, scope: String? = nil, directChatId: String? = nil, expiresAt: String? = nil) {
        self.blockedUserId = blockedUserId
        self.scope = scope
        self.directChatId = directChatId
        self.expiresAt = expiresAt
    }
}

public struct UserBlock: Codable {
    public let tenantId: String?
    public let blockId: String?
    public let blockerUserId: String?
    public let blockedUserId: String?
    public let scope: String?
    public let status: String?
    public let directChatId: String?
    public let expiresAt: String?
    public let createdAt: String?
    public let updatedAt: String?


    public init(tenantId: String? = nil, blockId: String? = nil, blockerUserId: String? = nil, blockedUserId: String? = nil, scope: String? = nil, status: String? = nil, directChatId: String? = nil, expiresAt: String? = nil, createdAt: String? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.blockId = blockId
        self.blockerUserId = blockerUserId
        self.blockedUserId = blockedUserId
        self.scope = scope
        self.status = status
        self.directChatId = directChatId
        self.expiresAt = expiresAt
        self.createdAt = createdAt
        self.updatedAt = updatedAt
    }
}

public struct SocialWritePersistence: Codable {
    public let journalAuthority: Bool?
    public let snapshotStatus: String?


    public init(journalAuthority: Bool? = nil, snapshotStatus: String? = nil) {
        self.journalAuthority = journalAuthority
        self.snapshotStatus = snapshotStatus
    }
}

public struct EventActor: Codable {
    public let actorId: String?
    public let actorKind: String?
    public let actorSessionId: String?


    public init(actorId: String? = nil, actorKind: String? = nil, actorSessionId: String? = nil) {
        self.actorId = actorId
        self.actorKind = actorKind
        self.actorSessionId = actorSessionId
    }
}

public struct CommitEnvelopeResponse: Codable {
    public let eventId: String?
    public let tenantId: String?
    public let eventType: String?
    public let eventVersion: Int?
    public let aggregateType: String?
    public let aggregateId: String?
    public let scopeType: String?
    public let scopeId: String?
    public let orderingKey: String?
    public let orderingSeq: String?
    public let causationId: String?
    public let correlationId: String?
    public let idempotencyKey: String?
    public let actor_: EventActor?
    public let occurredAt: String?
    public let committedAt: String?
    public let payloadSchema: String?
    public let payload: String?
    public let retentionClass: String?
    public let auditClass: String?


    public init(eventId: String? = nil, tenantId: String? = nil, eventType: String? = nil, eventVersion: Int? = nil, aggregateType: String? = nil, aggregateId: String? = nil, scopeType: String? = nil, scopeId: String? = nil, orderingKey: String? = nil, orderingSeq: String? = nil, causationId: String? = nil, correlationId: String? = nil, idempotencyKey: String? = nil, actor_: EventActor? = nil, occurredAt: String? = nil, committedAt: String? = nil, payloadSchema: String? = nil, payload: String? = nil, retentionClass: String? = nil, auditClass: String? = nil) {
        self.eventId = eventId
        self.tenantId = tenantId
        self.eventType = eventType
        self.eventVersion = eventVersion
        self.aggregateType = aggregateType
        self.aggregateId = aggregateId
        self.scopeType = scopeType
        self.scopeId = scopeId
        self.orderingKey = orderingKey
        self.orderingSeq = orderingSeq
        self.causationId = causationId
        self.correlationId = correlationId
        self.idempotencyKey = idempotencyKey
        self.actor_ = actor_
        self.occurredAt = occurredAt
        self.committedAt = committedAt
        self.payloadSchema = payloadSchema
        self.payload = payload
        self.retentionClass = retentionClass
        self.auditClass = auditClass
    }
}

public struct OpenApiUserBlockResponse: Codable {
    public let userBlock: UserBlock?
    public let latestCommit: CommitEnvelopeResponse?
    public let persistence: SocialWritePersistence?


    public init(userBlock: UserBlock? = nil, latestCommit: CommitEnvelopeResponse? = nil, persistence: SocialWritePersistence? = nil) {
        self.userBlock = userBlock
        self.latestCommit = latestCommit
        self.persistence = persistence
    }
}

public struct SocialUserSearchResult: Codable {
    public let tenantId: String?
    public let userId: String?
    public let chatId: String?
    public let displayName: String?
    public let relationshipState: String?
    public let avatarUrl: String?
    public let email: String?
    public let phone: String?
    public let metadata: [String: Any]?


    public init(tenantId: String? = nil, userId: String? = nil, chatId: String? = nil, displayName: String? = nil, relationshipState: String? = nil, avatarUrl: String? = nil, email: String? = nil, phone: String? = nil, metadata: [String: Any]? = nil) {
        self.tenantId = tenantId
        self.userId = userId
        self.chatId = chatId
        self.displayName = displayName
        self.relationshipState = relationshipState
        self.avatarUrl = avatarUrl
        self.email = email
        self.phone = phone
        self.metadata = metadata
    }
}

public struct SubmitFriendRequestRequest: Codable {
    public let targetUserId: String?
    public let requestMessage: String?


    public init(targetUserId: String? = nil, requestMessage: String? = nil) {
        self.targetUserId = targetUserId
        self.requestMessage = requestMessage
    }
}

public struct FriendRequest: Codable {
    public let tenantId: String?
    public let friendRequestId: String?
    public let requesterUserId: String?
    public let targetUserId: String?
    public let status: String?
    public let requestMessage: String?
    public let expiredAt: String?
    public let createdAt: String?
    public let updatedAt: String?
    public let requesterDisplayName: String?
    public let requesterAvatarUrl: String?


    public init(tenantId: String? = nil, friendRequestId: String? = nil, requesterUserId: String? = nil, targetUserId: String? = nil, status: String? = nil, requestMessage: String? = nil, expiredAt: String? = nil, createdAt: String? = nil, updatedAt: String? = nil, requesterDisplayName: String? = nil, requesterAvatarUrl: String? = nil) {
        self.tenantId = tenantId
        self.friendRequestId = friendRequestId
        self.requesterUserId = requesterUserId
        self.targetUserId = targetUserId
        self.status = status
        self.requestMessage = requestMessage
        self.expiredAt = expiredAt
        self.createdAt = createdAt
        self.updatedAt = updatedAt
        self.requesterDisplayName = requesterDisplayName
        self.requesterAvatarUrl = requesterAvatarUrl
    }
}

public struct Friendship: Codable {
    public let tenantId: String?
    public let friendshipId: String?
    public let initiatorUserId: String?
    public let userLowId: String?
    public let userHighId: String?
    public let status: String?
    public let establishedAt: String?
    public let updatedAt: String?


    public init(tenantId: String? = nil, friendshipId: String? = nil, initiatorUserId: String? = nil, userLowId: String? = nil, userHighId: String? = nil, status: String? = nil, establishedAt: String? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.friendshipId = friendshipId
        self.initiatorUserId = initiatorUserId
        self.userLowId = userLowId
        self.userHighId = userHighId
        self.status = status
        self.establishedAt = establishedAt
        self.updatedAt = updatedAt
    }
}

public struct DirectChat: Codable {
    public let tenantId: String?
    public let directChatId: String?
    public let leftActorId: String?
    public let rightActorId: String?
    public let pairHash: String?
    public let status: String?
    public let conversationId: String?
    public let createdAt: String?
    public let updatedAt: String?


    public init(tenantId: String? = nil, directChatId: String? = nil, leftActorId: String? = nil, rightActorId: String? = nil, pairHash: String? = nil, status: String? = nil, conversationId: String? = nil, createdAt: String? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.directChatId = directChatId
        self.leftActorId = leftActorId
        self.rightActorId = rightActorId
        self.pairHash = pairHash
        self.status = status
        self.conversationId = conversationId
        self.createdAt = createdAt
        self.updatedAt = updatedAt
    }
}

public struct SocialFriendRequestAcceptedConversation: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let kind: String?
    public let createdAt: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, kind: String? = nil, createdAt: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.kind = kind
        self.createdAt = createdAt
    }
}

public struct SocialFriendRequestMutationResponse: Codable {
    public let friendRequest: FriendRequest?


    public init(friendRequest: FriendRequest? = nil) {
        self.friendRequest = friendRequest
    }
}

public struct SocialFriendRequestPendingCountResponse: Codable {
    public let count: Int?


    public init(count: Int? = nil) {
        self.count = count
    }
}

public struct SocialUserBlockSummary: Codable {
    public let blockId: String?
    public let blockerUserId: String?
    public let blockedUserId: String?
    public let scope: String?
    public let createdAt: String?


    public init(blockId: String? = nil, blockerUserId: String? = nil, blockedUserId: String? = nil, scope: String? = nil, createdAt: String? = nil) {
        self.blockId = blockId
        self.blockerUserId = blockerUserId
        self.blockedUserId = blockedUserId
        self.scope = scope
        self.createdAt = createdAt
    }
}

public struct SocialDirectChatView: Codable {
    public let directChatId: String?
    public let leftActorId: String?
    public let rightActorId: String?
    public let status: String?
    public let conversationId: String?
    public let createdAt: String?
    public let updatedAt: String?


    public init(directChatId: String? = nil, leftActorId: String? = nil, rightActorId: String? = nil, status: String? = nil, conversationId: String? = nil, createdAt: String? = nil, updatedAt: String? = nil) {
        self.directChatId = directChatId
        self.leftActorId = leftActorId
        self.rightActorId = rightActorId
        self.status = status
        self.conversationId = conversationId
        self.createdAt = createdAt
        self.updatedAt = updatedAt
    }
}

public struct SocialUserProfileView: Codable {
    public let userId: String?
    public let imNickname: String?
    public let imAvatarUrl: String?
    public let imStatusMessage: String?
    public let imOnlineStatus: String?
    public let lastActiveAt: String?


    public init(userId: String? = nil, imNickname: String? = nil, imAvatarUrl: String? = nil, imStatusMessage: String? = nil, imOnlineStatus: String? = nil, lastActiveAt: String? = nil) {
        self.userId = userId
        self.imNickname = imNickname
        self.imAvatarUrl = imAvatarUrl
        self.imStatusMessage = imStatusMessage
        self.imOnlineStatus = imOnlineStatus
        self.lastActiveAt = lastActiveAt
    }
}

public struct UpdateSocialUserProfileRequest: Codable {
    public let imNickname: String?
    public let imAvatarUrl: String?
    public let imStatusMessage: String?


    public init(imNickname: String? = nil, imAvatarUrl: String? = nil, imStatusMessage: String? = nil) {
        self.imNickname = imNickname
        self.imAvatarUrl = imAvatarUrl
        self.imStatusMessage = imStatusMessage
    }
}

public struct SocialUserSettingsView: Codable {
    public let settings: [String: Any]?


    public init(settings: [String: Any]? = nil) {
        self.settings = settings
    }
}

public struct UpdateSocialUserSettingsRequest: Codable {
    public let settings: [String: Any]?


    public init(settings: [String: Any]? = nil) {
        self.settings = settings
    }
}

public struct SharedChannelLinkSyncRequest: Codable {
    public let conversationId: String?
    public let sharedChannelPolicyId: String?
    public let externalConnectionId: String?
    public let localActorId: String?
    public let localActorKind: String?
    public let externalMemberId: String?
    public let requestKey: String?


    public init(conversationId: String? = nil, sharedChannelPolicyId: String? = nil, externalConnectionId: String? = nil, localActorId: String? = nil, localActorKind: String? = nil, externalMemberId: String? = nil, requestKey: String? = nil) {
        self.conversationId = conversationId
        self.sharedChannelPolicyId = sharedChannelPolicyId
        self.externalConnectionId = externalConnectionId
        self.localActorId = localActorId
        self.localActorKind = localActorKind
        self.externalMemberId = externalMemberId
        self.requestKey = requestKey
    }
}

public struct SharedChannelLinkSyncResponse: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let memberId: String?
    public let principalId: String?
    public let principalKind: String?
    public let role: String?
    public let state: String?
    public let joinedAt: String?
    public let invitedBy: String?
    public let removedAt: String?
    public let attributes: [String: String]?
    public let proofVersion: String?
    public let requestKey: String?
    public let status: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, memberId: String? = nil, principalId: String? = nil, principalKind: String? = nil, role: String? = nil, state: String? = nil, joinedAt: String? = nil, invitedBy: String? = nil, removedAt: String? = nil, attributes: [String: String]? = nil, proofVersion: String? = nil, requestKey: String? = nil, status: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.memberId = memberId
        self.principalId = principalId
        self.principalKind = principalKind
        self.role = role
        self.state = state
        self.joinedAt = joinedAt
        self.invitedBy = invitedBy
        self.removedAt = removedAt
        self.attributes = attributes
        self.proofVersion = proofVersion
        self.requestKey = requestKey
        self.status = status
    }
}

public struct ConversationBindingView: Codable {
    public let conversationId: String?
    public let businessType: String?
    public let businessId: String?


    public init(conversationId: String? = nil, businessType: String? = nil, businessId: String? = nil) {
        self.conversationId = conversationId
        self.businessType = businessType
        self.businessId = businessId
    }
}

public struct SocialFriendRequestAcceptanceResponse: Codable {
    public let friendRequest: FriendRequest?
    public let friendship: Friendship?
    public let directChat: DirectChat?
    public let conversation: SocialFriendRequestAcceptedConversation?


    public init(friendRequest: FriendRequest? = nil, friendship: Friendship? = nil, directChat: DirectChat? = nil, conversation: SocialFriendRequestAcceptedConversation? = nil) {
        self.friendRequest = friendRequest
        self.friendship = friendship
        self.directChat = directChat
        self.conversation = conversation
    }
}

public struct SocialFriendshipMutationResponse: Codable {
    public let friendship: Friendship?


    public init(friendship: Friendship? = nil) {
        self.friendship = friendship
    }
}

public struct CreateConversationRequest: Codable {
    public let conversationId: String?
    public let conversationType: String?
    public let groupName: String?
    public let clientRequestKey: String?
    public let initializeKnowledgebase: Bool?
    public let memberUserIds: [String]?
    public let agentAssignments: [ConversationAgentAssignment]?
    public let policyVersion: String?
    public let capabilityFlags: [String]?
    public let historyVisibility: String?
    public let retentionPolicyRef: String?


    public init(conversationId: String? = nil, conversationType: String? = nil, groupName: String? = nil, clientRequestKey: String? = nil, initializeKnowledgebase: Bool? = nil, memberUserIds: [String]? = nil, agentAssignments: [ConversationAgentAssignment]? = nil, policyVersion: String? = nil, capabilityFlags: [String]? = nil, historyVisibility: String? = nil, retentionPolicyRef: String? = nil) {
        self.conversationId = conversationId
        self.conversationType = conversationType
        self.groupName = groupName
        self.clientRequestKey = clientRequestKey
        self.initializeKnowledgebase = initializeKnowledgebase
        self.memberUserIds = memberUserIds
        self.agentAssignments = agentAssignments
        self.policyVersion = policyVersion
        self.capabilityFlags = capabilityFlags
        self.historyVisibility = historyVisibility
        self.retentionPolicyRef = retentionPolicyRef
    }
}

public struct ConversationAgentAssignment: Codable {
    public let agentId: String?
    public let revisionId: String?


    public init(agentId: String? = nil, revisionId: String? = nil) {
        self.agentId = agentId
        self.revisionId = revisionId
    }
}

public struct ConversationAgentAssignments: Codable {
    public let generation: String?
    public let source: String?
    public let agents: [ConversationAgentAssignment]?


    public init(generation: String? = nil, source: String? = nil, agents: [ConversationAgentAssignment]? = nil) {
        self.generation = generation
        self.source = source
        self.agents = agents
    }
}

public struct UpdateConversationAgentsRequest: Codable {
    public let expectedGeneration: String?
    public let agentAssignments: [ConversationAgentAssignment]?


    public init(expectedGeneration: String? = nil, agentAssignments: [ConversationAgentAssignment]? = nil) {
        self.expectedGeneration = expectedGeneration
        self.agentAssignments = agentAssignments
    }
}

public struct CreateAgentDialogRequest: Codable {
    public let agentId: String?
    public let conversationId: String?


    public init(agentId: String? = nil, conversationId: String? = nil) {
        self.agentId = agentId
        self.conversationId = conversationId
    }
}

public struct CreateAgentHandoffRequest: Codable {
    public let conversationId: String?
    public let targetId: String?
    public let targetKind: String?
    public let handoffSessionId: String?
    public let handoffReason: String?


    public init(conversationId: String? = nil, targetId: String? = nil, targetKind: String? = nil, handoffSessionId: String? = nil, handoffReason: String? = nil) {
        self.conversationId = conversationId
        self.targetId = targetId
        self.targetKind = targetKind
        self.handoffSessionId = handoffSessionId
        self.handoffReason = handoffReason
    }
}

public struct CreateSystemChannelRequest: Codable {
    public let conversationId: String?
    public let subscriberId: String?


    public init(conversationId: String? = nil, subscriberId: String? = nil) {
        self.conversationId = conversationId
        self.subscriberId = subscriberId
    }
}

public struct CreateThreadConversationRequest: Codable {
    public let conversationId: String?
    public let parentConversationId: String?
    public let rootMessageId: String?


    public init(conversationId: String? = nil, parentConversationId: String? = nil, rootMessageId: String? = nil) {
        self.conversationId = conversationId
        self.parentConversationId = parentConversationId
        self.rootMessageId = rootMessageId
    }
}

public struct BindDirectChatRequest: Codable {
    public let conversationId: String?
    public let directChatId: String?
    public let leftActorId: String?
    public let leftActorKind: String?
    public let rightActorId: String?
    public let rightActorKind: String?


    public init(conversationId: String? = nil, directChatId: String? = nil, leftActorId: String? = nil, leftActorKind: String? = nil, rightActorId: String? = nil, rightActorKind: String? = nil) {
        self.conversationId = conversationId
        self.directChatId = directChatId
        self.leftActorId = leftActorId
        self.leftActorKind = leftActorKind
        self.rightActorId = rightActorId
        self.rightActorKind = rightActorKind
    }
}

public struct CreateConversationResult: Codable {
    public let conversationId: String?
    public let eventId: String?
    public let requestKey: String?
    public let deliveryStatus: String?
    public let proofVersion: String?
    public let knowledgebaseInitialization: String?


    public init(conversationId: String? = nil, eventId: String? = nil, requestKey: String? = nil, deliveryStatus: String? = nil, proofVersion: String? = nil, knowledgebaseInitialization: String? = nil) {
        self.conversationId = conversationId
        self.eventId = eventId
        self.requestKey = requestKey
        self.deliveryStatus = deliveryStatus
        self.proofVersion = proofVersion
        self.knowledgebaseInitialization = knowledgebaseInitialization
    }
}

public struct UpdateRoomRequest: Codable {
    public let maxMembers: Int?


    public init(maxMembers: Int? = nil) {
        self.maxMembers = maxMembers
    }
}

public struct RoomDissolveResult: Codable {
    public let roomId: String?
    public let conversationId: String?
    public let accepted: Bool?
    public let status: String?
    public let eventId: String?
    public let archivedAt: String?


    public init(roomId: String? = nil, conversationId: String? = nil, accepted: Bool? = nil, status: String? = nil, eventId: String? = nil, archivedAt: String? = nil) {
        self.roomId = roomId
        self.conversationId = conversationId
        self.accepted = accepted
        self.status = status
        self.eventId = eventId
        self.archivedAt = archivedAt
    }
}

public struct CreateRoomRequest: Codable {
    public let conversationId: String?
    public let roomId: String?
    public let roomKind: String?
    public let maxMembers: Int?


    public init(conversationId: String? = nil, roomId: String? = nil, roomKind: String? = nil, maxMembers: Int? = nil) {
        self.conversationId = conversationId
        self.roomId = roomId
        self.roomKind = roomKind
        self.maxMembers = maxMembers
    }
}

public struct RoomView: Codable {
    public let roomId: String?
    public let roomKind: String?
    public let conversationId: String?
    public let activeMemberCount: Int?
    public let maxMembers: Int?


    public init(roomId: String? = nil, roomKind: String? = nil, conversationId: String? = nil, activeMemberCount: Int? = nil, maxMembers: Int? = nil) {
        self.roomId = roomId
        self.roomKind = roomKind
        self.conversationId = conversationId
        self.activeMemberCount = activeMemberCount
        self.maxMembers = maxMembers
    }
}

public struct EnterRoomResponse: Codable {
    public let member: ConversationMember?


    public init(member: ConversationMember? = nil) {
        self.member = member
    }
}

public struct AddConversationMemberRequest: Codable {
    public let principalId: String?
    public let principalKind: String?
    public let role: String?
    public let attributes: [String: Any]?


    public init(principalId: String? = nil, principalKind: String? = nil, role: String? = nil, attributes: [String: Any]? = nil) {
        self.principalId = principalId
        self.principalKind = principalKind
        self.role = role
        self.attributes = attributes
    }
}

public struct RemoveConversationMemberRequest: Codable {
    public let memberId: String?


    public init(memberId: String? = nil) {
        self.memberId = memberId
    }
}

public struct TransferConversationOwnerRequest: Codable {
    public let memberId: String?


    public init(memberId: String? = nil) {
        self.memberId = memberId
    }
}

public struct ChangeConversationMemberRoleRequest: Codable {
    public let memberId: String?
    public let role: String?


    public init(memberId: String? = nil, role: String? = nil) {
        self.memberId = memberId
        self.role = role
    }
}

public struct ConversationMember: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let memberId: String?
    public let principalId: String?
    public let principalKind: String?
    public let role: String?
    public let state: String?
    public let joinedAt: String?
    public let invitedBy: String?
    public let removedAt: String?
    public let attributes: [String: String]?


    public init(tenantId: String? = nil, conversationId: String? = nil, memberId: String? = nil, principalId: String? = nil, principalKind: String? = nil, role: String? = nil, state: String? = nil, joinedAt: String? = nil, invitedBy: String? = nil, removedAt: String? = nil, attributes: [String: String]? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.memberId = memberId
        self.principalId = principalId
        self.principalKind = principalKind
        self.role = role
        self.state = state
        self.joinedAt = joinedAt
        self.invitedBy = invitedBy
        self.removedAt = removedAt
        self.attributes = attributes
    }
}

public struct ReadCursorView: Codable {
    public let tenantId: String?
    public let conversationId: String?
    public let principalId: String?
    public let readSeq: String?
    public let updatedAt: String?


    public init(tenantId: String? = nil, conversationId: String? = nil, principalId: String? = nil, readSeq: String? = nil, updatedAt: String? = nil) {
        self.tenantId = tenantId
        self.conversationId = conversationId
        self.principalId = principalId
        self.readSeq = readSeq
        self.updatedAt = updatedAt
    }
}

public struct UpdateReadCursorRequest: Codable {
    public let readSeq: String?


    public init(readSeq: String? = nil) {
        self.readSeq = readSeq
    }
}

public struct TypingIndicatorListItem: Codable {
    public let userId: String?
    public let userKind: String?


    public init(userId: String? = nil, userKind: String? = nil) {
        self.userId = userId
        self.userKind = userKind
    }
}

public struct SignalTypingResult: Codable {
    public let delivered: Int?


    public init(delivered: Int? = nil) {
        self.delivered = delivered
    }
}

public struct DataPageInfo: Codable {
    public let mode: String?
    public let nextCursor: String?
    public let hasMore: Bool?


    public init(mode: String? = nil, nextCursor: String? = nil, hasMore: Bool? = nil) {
        self.mode = mode
        self.nextCursor = nextCursor
        self.hasMore = hasMore
    }
}

public struct DataChannelView: Codable {
    public let channelId: String?
    public let tenantId: String?
    public let organizationId: String?
    public let name: String?
    public let mode: String?
    public let deliveryClass: String?
    public let allowedProtocols: [String]?
    public let maxMembers: Int?
    public let maxPayloadBytes: String?
    public let ttlMs: String?
    public let maxRetainedMessages: Int?
    public let createdBy: String?
    public let createdAtMs: String?
    public let updatedAtMs: String?
    public let metadata: [String: String]?


    public init(channelId: String? = nil, tenantId: String? = nil, organizationId: String? = nil, name: String? = nil, mode: String? = nil, deliveryClass: String? = nil, allowedProtocols: [String]? = nil, maxMembers: Int? = nil, maxPayloadBytes: String? = nil, ttlMs: String? = nil, maxRetainedMessages: Int? = nil, createdBy: String? = nil, createdAtMs: String? = nil, updatedAtMs: String? = nil, metadata: [String: String]? = nil) {
        self.channelId = channelId
        self.tenantId = tenantId
        self.organizationId = organizationId
        self.name = name
        self.mode = mode
        self.deliveryClass = deliveryClass
        self.allowedProtocols = allowedProtocols
        self.maxMembers = maxMembers
        self.maxPayloadBytes = maxPayloadBytes
        self.ttlMs = ttlMs
        self.maxRetainedMessages = maxRetainedMessages
        self.createdBy = createdBy
        self.createdAtMs = createdAtMs
        self.updatedAtMs = updatedAtMs
        self.metadata = metadata
    }
}

public struct DataChannelListData: Codable {
    public let items: [DataChannelView]?
    public let pageInfo: DataPageInfo?


    public init(items: [DataChannelView]? = nil, pageInfo: DataPageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct DataMemberView: Codable {
    public let channelId: String?
    public let principalId: String?
    public let principalKind: String?
    public let role: String?
    public let joinedAtMs: String?


    public init(channelId: String? = nil, principalId: String? = nil, principalKind: String? = nil, role: String? = nil, joinedAtMs: String? = nil) {
        self.channelId = channelId
        self.principalId = principalId
        self.principalKind = principalKind
        self.role = role
        self.joinedAtMs = joinedAtMs
    }
}

public struct DataMemberListData: Codable {
    public let items: [DataMemberView]?
    public let pageInfo: DataPageInfo?


    public init(items: [DataMemberView]? = nil, pageInfo: DataPageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct DataMessageView: Codable {
    public let messageId: String?
    public let channelId: String?
    public let seq: String?
    public let senderPrincipalId: String?
    public let senderPrincipalKind: String?
    public let senderDeviceId: String?
    public let clientMessageId: String?
    public let deliveryClass: String?
    public let protocol_: String?
    public let priority: Int?
    public let contentType: String?
    public let payload: String?
    public let payloadBytes: String?
    public let createdAtMs: String?
    public let expiresAtMs: String?
    public let checksum: String?


    public init(messageId: String? = nil, channelId: String? = nil, seq: String? = nil, senderPrincipalId: String? = nil, senderPrincipalKind: String? = nil, senderDeviceId: String? = nil, clientMessageId: String? = nil, deliveryClass: String? = nil, protocol_: String? = nil, priority: Int? = nil, contentType: String? = nil, payload: String? = nil, payloadBytes: String? = nil, createdAtMs: String? = nil, expiresAtMs: String? = nil, checksum: String? = nil) {
        self.messageId = messageId
        self.channelId = channelId
        self.seq = seq
        self.senderPrincipalId = senderPrincipalId
        self.senderPrincipalKind = senderPrincipalKind
        self.senderDeviceId = senderDeviceId
        self.clientMessageId = clientMessageId
        self.deliveryClass = deliveryClass
        self.protocol_ = protocol_
        self.priority = priority
        self.contentType = contentType
        self.payload = payload
        self.payloadBytes = payloadBytes
        self.createdAtMs = createdAtMs
        self.expiresAtMs = expiresAtMs
        self.checksum = checksum
    }
}

public struct DataPublishResultView: Codable {
    public let duplicate: Bool?
    public let deliveredLinks: String?
    public let droppedLinks: String?
    public let message: DataMessageView?


    public init(duplicate: Bool? = nil, deliveredLinks: String? = nil, droppedLinks: String? = nil, message: DataMessageView? = nil) {
        self.duplicate = duplicate
        self.deliveredLinks = deliveredLinks
        self.droppedLinks = droppedLinks
        self.message = message
    }
}

public struct DataMessageListData: Codable {
    public let channelId: String?
    public let items: [DataMessageView]?
    public let pageInfo: DataPageInfo?
    public let trimmedThroughSeq: String?
    public let ackedSeq: String?


    public init(channelId: String? = nil, items: [DataMessageView]? = nil, pageInfo: DataPageInfo? = nil, trimmedThroughSeq: String? = nil, ackedSeq: String? = nil) {
        self.channelId = channelId
        self.items = items
        self.pageInfo = pageInfo
        self.trimmedThroughSeq = trimmedThroughSeq
        self.ackedSeq = ackedSeq
    }
}

public struct DataAckView: Codable {
    public let channelId: String?
    public let ackedSeq: String?
    public let trimmedThroughSeq: String?


    public init(channelId: String? = nil, ackedSeq: String? = nil, trimmedThroughSeq: String? = nil) {
        self.channelId = channelId
        self.ackedSeq = ackedSeq
        self.trimmedThroughSeq = trimmedThroughSeq
    }
}

public struct DataTransferStatsView: Codable {
    public let channelCount: String?
    public let activeLinkCount: String?
    public let totalChannelsCreated: String?
    public let totalChannelsDeleted: String?
    public let totalMessagesPublished: String?
    public let totalMessageBytes: String?
    public let totalDeliveries: String?
    public let totalRealtimeDropped: String?
    public let totalBackpressureDropped: String?
    public let totalRateLimited: String?
    public let totalDuplicates: String?
    public let totalTrimmedMessages: String?
    public let pendingMessages: String?


    public init(channelCount: String? = nil, activeLinkCount: String? = nil, totalChannelsCreated: String? = nil, totalChannelsDeleted: String? = nil, totalMessagesPublished: String? = nil, totalMessageBytes: String? = nil, totalDeliveries: String? = nil, totalRealtimeDropped: String? = nil, totalBackpressureDropped: String? = nil, totalRateLimited: String? = nil, totalDuplicates: String? = nil, totalTrimmedMessages: String? = nil, pendingMessages: String? = nil) {
        self.channelCount = channelCount
        self.activeLinkCount = activeLinkCount
        self.totalChannelsCreated = totalChannelsCreated
        self.totalChannelsDeleted = totalChannelsDeleted
        self.totalMessagesPublished = totalMessagesPublished
        self.totalMessageBytes = totalMessageBytes
        self.totalDeliveries = totalDeliveries
        self.totalRealtimeDropped = totalRealtimeDropped
        self.totalBackpressureDropped = totalBackpressureDropped
        self.totalRateLimited = totalRateLimited
        self.totalDuplicates = totalDuplicates
        self.totalTrimmedMessages = totalTrimmedMessages
        self.pendingMessages = pendingMessages
    }
}

public struct CreateDataChannelRequest: Codable {
    public let name: String?
    public let mode: String?
    public let deliveryClass: String?
    public let allowedProtocols: [String]?
    public let directPeerPrincipalId: String?
    public let directPeerPrincipalKind: String?
    public let maxMembers: Int?
    public let maxPayloadBytes: String?
    public let ttlMs: String?
    public let maxRetainedMessages: Int?
    public let metadata: [String: String]?


    public init(name: String? = nil, mode: String? = nil, deliveryClass: String? = nil, allowedProtocols: [String]? = nil, directPeerPrincipalId: String? = nil, directPeerPrincipalKind: String? = nil, maxMembers: Int? = nil, maxPayloadBytes: String? = nil, ttlMs: String? = nil, maxRetainedMessages: Int? = nil, metadata: [String: String]? = nil) {
        self.name = name
        self.mode = mode
        self.deliveryClass = deliveryClass
        self.allowedProtocols = allowedProtocols
        self.directPeerPrincipalId = directPeerPrincipalId
        self.directPeerPrincipalKind = directPeerPrincipalKind
        self.maxMembers = maxMembers
        self.maxPayloadBytes = maxPayloadBytes
        self.ttlMs = ttlMs
        self.maxRetainedMessages = maxRetainedMessages
        self.metadata = metadata
    }
}

public struct UpdateDataChannelRequest: Codable {
    public let name: String?
    public let deliveryClass: String?
    public let allowedProtocols: [String]?
    public let ttlMs: String?
    public let maxRetainedMessages: Int?
    public let metadata: [String: String]?


    public init(name: String? = nil, deliveryClass: String? = nil, allowedProtocols: [String]? = nil, ttlMs: String? = nil, maxRetainedMessages: Int? = nil, metadata: [String: String]? = nil) {
        self.name = name
        self.deliveryClass = deliveryClass
        self.allowedProtocols = allowedProtocols
        self.ttlMs = ttlMs
        self.maxRetainedMessages = maxRetainedMessages
        self.metadata = metadata
    }
}

public struct AddDataMemberRequest: Codable {
    public let principalId: String?
    public let principalKind: String?
    public let role: String?


    public init(principalId: String? = nil, principalKind: String? = nil, role: String? = nil) {
        self.principalId = principalId
        self.principalKind = principalKind
        self.role = role
    }
}

public struct PublishDataMessageRequest: Codable {
    public let clientMessageId: String?
    public let deliveryClass: String?
    public let protocol_: String?
    public let priority: Int?
    public let contentType: String?
    public let payload: String?
    public let ttlMs: String?
    public let excludeDeviceId: String?


    public init(clientMessageId: String? = nil, deliveryClass: String? = nil, protocol_: String? = nil, priority: Int? = nil, contentType: String? = nil, payload: String? = nil, ttlMs: String? = nil, excludeDeviceId: String? = nil) {
        self.clientMessageId = clientMessageId
        self.deliveryClass = deliveryClass
        self.protocol_ = protocol_
        self.priority = priority
        self.contentType = contentType
        self.payload = payload
        self.ttlMs = ttlMs
        self.excludeDeviceId = excludeDeviceId
    }
}

public struct AckDataMessagesRequest: Codable {
    public let ackedSeq: String?


    public init(ackedSeq: String? = nil) {
        self.ackedSeq = ackedSeq
    }
}

public struct SdkWorkApiResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SdkWorkPageData: Codable {
    public let items: [[String: Any]]?
    public let pageInfo: PageInfo?


    public init(items: [[String: Any]]? = nil, pageInfo: PageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct SdkWorkCommandData: Codable {
    public let accepted: Bool?
    public let resourceId: String?
    public let status: String?


    public init(accepted: Bool? = nil, resourceId: String? = nil, status: String? = nil) {
        self.accepted = accepted
        self.resourceId = resourceId
        self.status = status
    }
}

public struct PageInfo: Codable {
    public let mode: String?
    public let page: Int?
    public let pageSize: Int?
    public let totalItems: String?
    public let totalPages: Int?
    public let nextCursor: String?
    public let hasMore: Bool?


    public init(mode: String? = nil, page: Int? = nil, pageSize: Int? = nil, totalItems: String? = nil, totalPages: Int? = nil, nextCursor: String? = nil, hasMore: Bool? = nil) {
        self.mode = mode
        self.page = page
        self.pageSize = pageSize
        self.totalItems = totalItems
        self.totalPages = totalPages
        self.nextCursor = nextCursor
        self.hasMore = hasMore
    }
}

public struct ProblemDetail: Codable {
    public let type: String?
    public let title: String?
    public let status: Int?
    public let detail: String?
    public let instance: String?
    public let code: Int?
    public let traceId: String?
    public let i18nKey: String?
    public let locale: String?
    public let errors: [FieldError]?


    public init(type: String? = nil, title: String? = nil, status: Int? = nil, detail: String? = nil, instance: String? = nil, code: Int? = nil, traceId: String? = nil, i18nKey: String? = nil, locale: String? = nil, errors: [FieldError]? = nil) {
        self.type = type
        self.title = title
        self.status = status
        self.detail = detail
        self.instance = instance
        self.code = code
        self.traceId = traceId
        self.i18nKey = i18nKey
        self.locale = locale
        self.errors = errors
    }
}

public struct FieldError: Codable {
    public let field: String?
    public let message: String?
    public let code: Int?
    public let i18nKey: String?
    public let params: [String: String]?


    public init(field: String? = nil, message: String? = nil, code: Int? = nil, i18nKey: String? = nil, params: [String: String]? = nil) {
        self.field = field
        self.message = message
        self.code = code
        self.i18nKey = i18nKey
        self.params = params
    }
}

public struct SdkWorkListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SdkWorkCommandResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpaceCreateRequest: Codable {
    public let spaceName: String?
    public let spaceType: String?
    public let description: String?


    public init(spaceName: String? = nil, spaceType: String? = nil, description: String? = nil) {
        self.spaceName = spaceName
        self.spaceType = spaceType
        self.description = description
    }
}

public struct SpaceUpdateRequest: Codable {
    public let spaceName: String?
    public let description: String?


    public init(spaceName: String? = nil, description: String? = nil) {
        self.spaceName = spaceName
        self.description = description
    }
}

public struct SpaceView: Codable {
    public let spaceId: String?
    public let spaceName: String?
    public let spaceType: String?
    public let ownerUserId: String?
    public let createdAt: String?


    public init(spaceId: String? = nil, spaceName: String? = nil, spaceType: String? = nil, ownerUserId: String? = nil, createdAt: String? = nil) {
        self.spaceId = spaceId
        self.spaceName = spaceName
        self.spaceType = spaceType
        self.ownerUserId = ownerUserId
        self.createdAt = createdAt
    }
}

public struct SpaceMemberCreateRequest: Codable {
    public let userId: String?
    public let role: String?


    public init(userId: String? = nil, role: String? = nil) {
        self.userId = userId
        self.role = role
    }
}

public struct SpaceMemberUpdateRequest: Codable {
    public let role: String?


    public init(role: String? = nil) {
        self.role = role
    }
}

public struct SpaceMemberView: Codable {
    public let userId: String?
    public let role: String?


    public init(userId: String? = nil, role: String? = nil) {
        self.userId = userId
        self.role = role
    }
}

public struct SpaceGroupCreateRequest: Codable {
    public let groupName: String?
    public let description: String?


    public init(groupName: String? = nil, description: String? = nil) {
        self.groupName = groupName
        self.description = description
    }
}

public struct SpaceGroupUpdateRequest: Codable {
    public let groupName: String?
    public let description: String?


    public init(groupName: String? = nil, description: String? = nil) {
        self.groupName = groupName
        self.description = description
    }
}

public struct SpaceGroupTransferOwnerRequest: Codable {
    public let newOwnerUserId: String?


    public init(newOwnerUserId: String? = nil) {
        self.newOwnerUserId = newOwnerUserId
    }
}

public struct SpaceGroupView: Codable {
    public let groupId: String?
    public let groupName: String?


    public init(groupId: String? = nil, groupName: String? = nil) {
        self.groupId = groupId
        self.groupName = groupName
    }
}

public struct SpaceGroupMemberCreateRequest: Codable {
    public let userId: String?
    public let role: String?
    public let nickname: String?


    public init(userId: String? = nil, role: String? = nil, nickname: String? = nil) {
        self.userId = userId
        self.role = role
        self.nickname = nickname
    }
}

public struct SpaceGroupMemberUpdateRequest: Codable {
    public let role: String?
    public let nickname: String?
    public let muteUntil: String?


    public init(role: String? = nil, nickname: String? = nil, muteUntil: String? = nil) {
        self.role = role
        self.nickname = nickname
        self.muteUntil = muteUntil
    }
}

public struct SpaceGroupMemberView: Codable {
    public let userId: String?
    public let role: String?
    public let nickname: String?
    public let muteUntil: String?
    public let joinedAt: String?


    public init(userId: String? = nil, role: String? = nil, nickname: String? = nil, muteUntil: String? = nil, joinedAt: String? = nil) {
        self.userId = userId
        self.role = role
        self.nickname = nickname
        self.muteUntil = muteUntil
        self.joinedAt = joinedAt
    }
}

public struct SpaceChannelCreateRequest: Codable {
    public let channelName: String?
    public let channelType: String?


    public init(channelName: String? = nil, channelType: String? = nil) {
        self.channelName = channelName
        self.channelType = channelType
    }
}

public struct SpaceChannelUpdateRequest: Codable {
    public let channelName: String?


    public init(channelName: String? = nil) {
        self.channelName = channelName
    }
}

public struct SpaceChannelView: Codable {
    public let channelId: String?
    public let channelName: String?
    public let channelType: String?


    public init(channelId: String? = nil, channelName: String? = nil, channelType: String? = nil) {
        self.channelId = channelId
        self.channelName = channelName
        self.channelType = channelType
    }
}

public struct SpaceChannelAccessRuleCreateRequest: Codable {
    public let ruleType: String?
    public let principalKind: String?
    public let principalId: String?
    public let permission: String?


    public init(ruleType: String? = nil, principalKind: String? = nil, principalId: String? = nil, permission: String? = nil) {
        self.ruleType = ruleType
        self.principalKind = principalKind
        self.principalId = principalId
        self.permission = permission
    }
}

public struct SpaceChannelAccessRuleView: Codable {
    public let ruleId: String?
    public let channelId: String?
    public let ruleType: String?
    public let principalKind: String?
    public let principalId: String?
    public let permission: String?
    public let createdAt: String?


    public init(ruleId: String? = nil, channelId: String? = nil, ruleType: String? = nil, principalKind: String? = nil, principalId: String? = nil, permission: String? = nil, createdAt: String? = nil) {
        self.ruleId = ruleId
        self.channelId = channelId
        self.ruleType = ruleType
        self.principalKind = principalKind
        self.principalId = principalId
        self.permission = permission
        self.createdAt = createdAt
    }
}

public struct SpaceInviteCreateRequest: Codable {
    public let inviteeUserId: String?
    public let inviteeEmail: String?
    public let inviteePhone: String?
    public let targetType: String?
    public let targetId: String?
    public let role: String?
    public let message: String?
    public let expiresAt: String?


    public init(inviteeUserId: String? = nil, inviteeEmail: String? = nil, inviteePhone: String? = nil, targetType: String? = nil, targetId: String? = nil, role: String? = nil, message: String? = nil, expiresAt: String? = nil) {
        self.inviteeUserId = inviteeUserId
        self.inviteeEmail = inviteeEmail
        self.inviteePhone = inviteePhone
        self.targetType = targetType
        self.targetId = targetId
        self.role = role
        self.message = message
        self.expiresAt = expiresAt
    }
}

public struct SpaceInviteView: Codable {
    public let invitationId: String?
    public let inviterUserId: String?
    public let inviteeUserId: String?
    public let targetType: String?
    public let targetId: String?
    public let role: String?
    public let status: String?
    public let createdAt: String?


    public init(invitationId: String? = nil, inviterUserId: String? = nil, inviteeUserId: String? = nil, targetType: String? = nil, targetId: String? = nil, role: String? = nil, status: String? = nil, createdAt: String? = nil) {
        self.invitationId = invitationId
        self.inviterUserId = inviterUserId
        self.inviteeUserId = inviteeUserId
        self.targetType = targetType
        self.targetId = targetId
        self.role = role
        self.status = status
        self.createdAt = createdAt
    }
}

public struct SpaceBanCreateRequest: Codable {
    public let userId: String?
    public let reason: String?


    public init(userId: String? = nil, reason: String? = nil) {
        self.userId = userId
        self.reason = reason
    }
}

public struct SpaceBanView: Codable {
    public let userId: String?
    public let reason: String?


    public init(userId: String? = nil, reason: String? = nil) {
        self.userId = userId
        self.reason = reason
    }
}

public struct TextContentPart: Codable {
    public let kind: String
    public let text: String


    public init(kind: String, text: String) {
        self.kind = kind
        self.text = text
    }
}

public struct DataContentPart: Codable {
    public let kind: String
    public let schemaRef: String
    public let encoding: String
    public let payload: String


    public init(kind: String, schemaRef: String, encoding: String, payload: String) {
        self.kind = kind
        self.schemaRef = schemaRef
        self.encoding = encoding
        self.payload = payload
    }
}

public struct MediaContentPart: Codable {
    public let kind: String
    public let drive: DriveReference
    public let resource: MediaResource
    public let mediaRole: String?


    public init(kind: String, drive: DriveReference, resource: MediaResource, mediaRole: String? = nil) {
        self.kind = kind
        self.drive = drive
        self.resource = resource
        self.mediaRole = mediaRole
    }
}

public struct MentionContentPart: Codable {
    public let kind: String
    public let targetKind: String
    public let targetId: String
    public let displayText: String
    public let assignmentGeneration: String


    public init(kind: String, targetKind: String, targetId: String, displayText: String, assignmentGeneration: String) {
        self.kind = kind
        self.targetKind = targetKind
        self.targetId = targetId
        self.displayText = displayText
        self.assignmentGeneration = assignmentGeneration
    }
}

public struct SignalContentPart: Codable {
    public let kind: String
    public let signalType: String
    public let schemaRef: String?
    public let payload: String


    public init(kind: String, signalType: String, schemaRef: String? = nil, payload: String) {
        self.kind = kind
        self.signalType = signalType
        self.schemaRef = schemaRef
        self.payload = payload
    }
}

public struct StreamRefContentPart: Codable {
    public let kind: String
    public let streamId: String
    public let streamType: String
    public let state: String


    public init(kind: String, streamId: String, streamType: String, state: String) {
        self.kind = kind
        self.streamId = streamId
        self.streamType = streamType
        self.state = state
    }
}

public struct CloudCreateUserRequest: Codable {
    public let userId: String?
    public let nickname: String?
    public let avatarUrl: String?
    public let gender: String?
    public let profile: [String: Any]?
    public let customFields: [String: Any]?
    public let tags: [String]?
    public let platformUserId: String?


    public init(userId: String? = nil, nickname: String? = nil, avatarUrl: String? = nil, gender: String? = nil, profile: [String: Any]? = nil, customFields: [String: Any]? = nil, tags: [String]? = nil, platformUserId: String? = nil) {
        self.userId = userId
        self.nickname = nickname
        self.avatarUrl = avatarUrl
        self.gender = gender
        self.profile = profile
        self.customFields = customFields
        self.tags = tags
        self.platformUserId = platformUserId
    }
}

public struct CloudUpdateUserRequest: Codable {
    public let nickname: String?
    public let avatarUrl: String?
    public let gender: String?
    public let profile: [String: Any]?
    public let customFields: [String: Any]?
    public let tags: [String]?
    public let status: String?


    public init(nickname: String? = nil, avatarUrl: String? = nil, gender: String? = nil, profile: [String: Any]? = nil, customFields: [String: Any]? = nil, tags: [String]? = nil, status: String? = nil) {
        self.nickname = nickname
        self.avatarUrl = avatarUrl
        self.gender = gender
        self.profile = profile
        self.customFields = customFields
        self.tags = tags
        self.status = status
    }
}

public struct CloudUser: Codable {
    public let userId: String?
    public let nickname: String?
    public let avatarUrl: String?
    public let gender: String?
    public let profile: [String: Any]?
    public let customFields: [String: Any]?
    public let tags: [String]?
    public let status: String?
    public let platformUserId: String?
    public let createdAt: String?
    public let updatedAt: String?
    public let lastActiveAt: String?
    public let deactivatedAt: String?


    public init(userId: String? = nil, nickname: String? = nil, avatarUrl: String? = nil, gender: String? = nil, profile: [String: Any]? = nil, customFields: [String: Any]? = nil, tags: [String]? = nil, status: String? = nil, platformUserId: String? = nil, createdAt: String? = nil, updatedAt: String? = nil, lastActiveAt: String? = nil, deactivatedAt: String? = nil) {
        self.userId = userId
        self.nickname = nickname
        self.avatarUrl = avatarUrl
        self.gender = gender
        self.profile = profile
        self.customFields = customFields
        self.tags = tags
        self.status = status
        self.platformUserId = platformUserId
        self.createdAt = createdAt
        self.updatedAt = updatedAt
        self.lastActiveAt = lastActiveAt
        self.deactivatedAt = deactivatedAt
    }
}

public struct CloudIssueTokenRequest: Codable {
    public let deviceId: String?
    public let deviceName: String?
    public let deviceType: String?
    public let osVersion: String?
    public let clientVersion: String?
    public let expiresInSeconds: String?


    public init(deviceId: String? = nil, deviceName: String? = nil, deviceType: String? = nil, osVersion: String? = nil, clientVersion: String? = nil, expiresInSeconds: String? = nil) {
        self.deviceId = deviceId
        self.deviceName = deviceName
        self.deviceType = deviceType
        self.osVersion = osVersion
        self.clientVersion = clientVersion
        self.expiresInSeconds = expiresInSeconds
    }
}

public struct CloudToken: Codable {
    public let userId: String?
    public let sessionId: String?
    public let deviceId: String?
    public let token: String?
    public let expiresAt: String?


    public init(userId: String? = nil, sessionId: String? = nil, deviceId: String? = nil, token: String? = nil, expiresAt: String? = nil) {
        self.userId = userId
        self.sessionId = sessionId
        self.deviceId = deviceId
        self.token = token
        self.expiresAt = expiresAt
    }
}

public struct CloudDevice: Codable {
    public let deviceId: String?
    public let userId: String?
    public let deviceName: String?
    public let deviceType: String?
    public let osVersion: String?
    public let clientVersion: String?
    public let status: String?
    public let createdAt: String?
    public let lastActiveAt: String?
    public let revokedAt: String?


    public init(deviceId: String? = nil, userId: String? = nil, deviceName: String? = nil, deviceType: String? = nil, osVersion: String? = nil, clientVersion: String? = nil, status: String? = nil, createdAt: String? = nil, lastActiveAt: String? = nil, revokedAt: String? = nil) {
        self.deviceId = deviceId
        self.userId = userId
        self.deviceName = deviceName
        self.deviceType = deviceType
        self.osVersion = osVersion
        self.clientVersion = clientVersion
        self.status = status
        self.createdAt = createdAt
        self.lastActiveAt = lastActiveAt
        self.revokedAt = revokedAt
    }
}

public struct CloudCreateDirectConversationRequest: Codable {
    public let peerUserId: String?


    public init(peerUserId: String? = nil) {
        self.peerUserId = peerUserId
    }
}

public struct CloudCreateGroupConversationRequest: Codable {
    public let name: String?
    public let memberUserIds: [String]?
    public let maxMembers: String?
    public let avatarUrl: String?
    public let ownerUserId: String?


    public init(name: String? = nil, memberUserIds: [String]? = nil, maxMembers: String? = nil, avatarUrl: String? = nil, ownerUserId: String? = nil) {
        self.name = name
        self.memberUserIds = memberUserIds
        self.maxMembers = maxMembers
        self.avatarUrl = avatarUrl
        self.ownerUserId = ownerUserId
    }
}

public struct CloudUpdateConversationRequest: Codable {
    public let name: String?
    public let avatarUrl: String?
    public let announcement: String?


    public init(name: String? = nil, avatarUrl: String? = nil, announcement: String? = nil) {
        self.name = name
        self.avatarUrl = avatarUrl
        self.announcement = announcement
    }
}

public struct CloudCreateGameRoomRequest: Codable {
    public let gameId: String?
    public let name: String?
    public let ownerUserId: String?
    public let memberUserIds: [String]?
    public let maxMembers: String?
    public let metadata: [String: Any]?


    public init(gameId: String? = nil, name: String? = nil, ownerUserId: String? = nil, memberUserIds: [String]? = nil, maxMembers: String? = nil, metadata: [String: Any]? = nil) {
        self.gameId = gameId
        self.name = name
        self.ownerUserId = ownerUserId
        self.memberUserIds = memberUserIds
        self.maxMembers = maxMembers
        self.metadata = metadata
    }
}

public struct CloudUpdateGameRoomRequest: Codable {
    public let name: String?
    public let maxMembers: String?
    public let metadata: [String: Any]?


    public init(name: String? = nil, maxMembers: String? = nil, metadata: [String: Any]? = nil) {
        self.name = name
        self.maxMembers = maxMembers
        self.metadata = metadata
    }
}

public struct CloudGameRoom: Codable {
    public let roomId: String?
    public let conversationId: String?
    public let gameId: String?
    public let name: String?
    public let ownerUserId: String?
    public let status: String?
    public let memberCount: String?
    public let maxMembers: String?
    public let metadata: [String: Any]?
    public let createdAt: String?
    public let updatedAt: String?
    public let dissolvedAt: String?


    public init(roomId: String? = nil, conversationId: String? = nil, gameId: String? = nil, name: String? = nil, ownerUserId: String? = nil, status: String? = nil, memberCount: String? = nil, maxMembers: String? = nil, metadata: [String: Any]? = nil, createdAt: String? = nil, updatedAt: String? = nil, dissolvedAt: String? = nil) {
        self.roomId = roomId
        self.conversationId = conversationId
        self.gameId = gameId
        self.name = name
        self.ownerUserId = ownerUserId
        self.status = status
        self.memberCount = memberCount
        self.maxMembers = maxMembers
        self.metadata = metadata
        self.createdAt = createdAt
        self.updatedAt = updatedAt
        self.dissolvedAt = dissolvedAt
    }
}

public struct CloudConversation: Codable {
    public let conversationId: String?
    public let conversationType: String?
    public let name: String?
    public let avatarUrl: String?
    public let announcement: String?
    public let ownerUserId: String?
    public let memberCount: String?
    public let maxMembers: String?
    public let status: String?
    public let peerUserId: String?
    public let lastMessageId: String?
    public let lastMessageSeq: String?
    public let lastMessageAt: String?
    public let lastMessageSummary: String?
    public let unreadCount: String?
    public let pinned: Bool?
    public let muted: Bool?
    public let createdAt: String?
    public let updatedAt: String?


    public init(conversationId: String? = nil, conversationType: String? = nil, name: String? = nil, avatarUrl: String? = nil, announcement: String? = nil, ownerUserId: String? = nil, memberCount: String? = nil, maxMembers: String? = nil, status: String? = nil, peerUserId: String? = nil, lastMessageId: String? = nil, lastMessageSeq: String? = nil, lastMessageAt: String? = nil, lastMessageSummary: String? = nil, unreadCount: String? = nil, pinned: Bool? = nil, muted: Bool? = nil, createdAt: String? = nil, updatedAt: String? = nil) {
        self.conversationId = conversationId
        self.conversationType = conversationType
        self.name = name
        self.avatarUrl = avatarUrl
        self.announcement = announcement
        self.ownerUserId = ownerUserId
        self.memberCount = memberCount
        self.maxMembers = maxMembers
        self.status = status
        self.peerUserId = peerUserId
        self.lastMessageId = lastMessageId
        self.lastMessageSeq = lastMessageSeq
        self.lastMessageAt = lastMessageAt
        self.lastMessageSummary = lastMessageSummary
        self.unreadCount = unreadCount
        self.pinned = pinned
        self.muted = muted
        self.createdAt = createdAt
        self.updatedAt = updatedAt
    }
}

public struct CloudMember: Codable {
    public let conversationId: String?
    public let userId: String?
    public let role: String?
    public let state: String?
    public let nickname: String?
    public let mutedUntil: String?
    public let joinedAt: String?


    public init(conversationId: String? = nil, userId: String? = nil, role: String? = nil, state: String? = nil, nickname: String? = nil, mutedUntil: String? = nil, joinedAt: String? = nil) {
        self.conversationId = conversationId
        self.userId = userId
        self.role = role
        self.state = state
        self.nickname = nickname
        self.mutedUntil = mutedUntil
        self.joinedAt = joinedAt
    }
}

public struct CloudUpdateMemberRequest: Codable {
    public let role: String?
    public let nickname: String?
    public let mutedUntil: String?


    public init(role: String? = nil, nickname: String? = nil, mutedUntil: String? = nil) {
        self.role = role
        self.nickname = nickname
        self.mutedUntil = mutedUntil
    }
}

public struct CloudAddMembersRequest: Codable {
    public let userIds: [String]?


    public init(userIds: [String]? = nil) {
        self.userIds = userIds
    }
}

public struct CloudTransferOwnerRequest: Codable {
    public let newOwnerUserId: String?


    public init(newOwnerUserId: String? = nil) {
        self.newOwnerUserId = newOwnerUserId
    }
}

public struct CloudConversationPreferencesRequest: Codable {
    public let pinned: Bool?
    public let muted: Bool?
    public let hidden: Bool?


    public init(pinned: Bool? = nil, muted: Bool? = nil, hidden: Bool? = nil) {
        self.pinned = pinned
        self.muted = muted
        self.hidden = hidden
    }
}

public struct CloudConversationPreferences: Codable {
    public let conversationId: String?
    public let pinned: Bool?
    public let muted: Bool?
    public let hidden: Bool?


    public init(conversationId: String? = nil, pinned: Bool? = nil, muted: Bool? = nil, hidden: Bool? = nil) {
        self.conversationId = conversationId
        self.pinned = pinned
        self.muted = muted
        self.hidden = hidden
    }
}

public struct CloudSendMessageRequest: Codable {
    public let messageType: String?
    public let payload: [String: Any]?
    public let clientMsgId: String?
    public let replyToMessageId: String?
    public let senderUserId: String?
    public let conversationId: String?


    public init(messageType: String? = nil, payload: [String: Any]? = nil, clientMsgId: String? = nil, replyToMessageId: String? = nil, senderUserId: String? = nil, conversationId: String? = nil) {
        self.messageType = messageType
        self.payload = payload
        self.clientMsgId = clientMsgId
        self.replyToMessageId = replyToMessageId
        self.senderUserId = senderUserId
        self.conversationId = conversationId
    }
}

public struct CloudMessage: Codable {
    public let conversationId: String?
    public let messageId: String?
    public let messageSeq: String?
    public let senderKind: String?
    public let senderUserId: String?
    public let clientMsgId: String?
    public let messageType: String?
    public let payload: [String: Any]?
    public let replyToMessageId: String?
    public let status: String?
    public let createdAt: String?
    public let updatedAt: String?
    public let editedAt: String?
    public let recalledAt: String?


    public init(conversationId: String? = nil, messageId: String? = nil, messageSeq: String? = nil, senderKind: String? = nil, senderUserId: String? = nil, clientMsgId: String? = nil, messageType: String? = nil, payload: [String: Any]? = nil, replyToMessageId: String? = nil, status: String? = nil, createdAt: String? = nil, updatedAt: String? = nil, editedAt: String? = nil, recalledAt: String? = nil) {
        self.conversationId = conversationId
        self.messageId = messageId
        self.messageSeq = messageSeq
        self.senderKind = senderKind
        self.senderUserId = senderUserId
        self.clientMsgId = clientMsgId
        self.messageType = messageType
        self.payload = payload
        self.replyToMessageId = replyToMessageId
        self.status = status
        self.createdAt = createdAt
        self.updatedAt = updatedAt
        self.editedAt = editedAt
        self.recalledAt = recalledAt
    }
}

public struct CloudMarkReadRequest: Codable {
    public let readSeq: String?


    public init(readSeq: String? = nil) {
        self.readSeq = readSeq
    }
}

public struct CloudSyncEvent: Codable {
    public let eventSeq: String?
    public let eventType: String?
    public let conversationId: String?
    public let messageId: String?
    public let payload: [String: Any]?
    public let createdAt: String?


    public init(eventSeq: String? = nil, eventType: String? = nil, conversationId: String? = nil, messageId: String? = nil, payload: [String: Any]? = nil, createdAt: String? = nil) {
        self.eventSeq = eventSeq
        self.eventType = eventType
        self.conversationId = conversationId
        self.messageId = messageId
        self.payload = payload
        self.createdAt = createdAt
    }
}

public struct CloudUsageMetric: Codable {
    public let metric: String?
    public let quantity: String?


    public init(metric: String? = nil, quantity: String? = nil) {
        self.metric = metric
        self.quantity = quantity
    }
}

public struct CloudUsageSummary: Codable {
    public let period: String?
    public let metrics: [CloudUsageMetric]?


    public init(period: String? = nil, metrics: [CloudUsageMetric]? = nil) {
        self.period = period
        self.metrics = metrics
    }
}

public struct CloudEditMessageRequest: Codable {
    public let messageType: String?
    public let payload: [String: Any]?


    public init(messageType: String? = nil, payload: [String: Any]? = nil) {
        self.messageType = messageType
        self.payload = payload
    }
}

public struct PresenceHeartbeatResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct PresenceMeRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RealtimeSubscriptionsSyncResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RealtimeEventsAckResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RealtimeEventsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsInviteResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsAcceptResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsRejectResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsEndResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsSignalsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsSignalsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsCredentialsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CallsSessionsCredentialsRefreshResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialUsersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialUsersProfileRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialUsersProfileUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialUsersSettingsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialUsersSettingsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendshipsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialDirectChatsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialDirectChatsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendRequestsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendRequestsPendingCountRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendRequestsAcceptResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendRequestsDeclineResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendRequestsCancelResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendshipsRemoveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialUserBlocksListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialUserBlocksCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialContactsTagsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialContactsTagsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialContactsRecommendationsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialContactsPreferencesRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialContactsPreferencesUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialContactsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct InboxListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ChatMeWelcomeEnsureResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentDialogsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentHandoffsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsSystemChannelsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsThreadsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsDirectChatsBindingsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsSharedChannelLinksSyncResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentHandoffRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentHandoffAcceptResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentHandoffResolveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentHandoffCloseResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersCurrentRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsAgentsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsBindingRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersAddResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersRemoveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersTransferOwnerResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersChangeRoleResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersLeaveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMembersAcceptInvitationResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsPreferencesRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsPreferencesUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsProfileRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsProfileUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsReadCursorRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsReadCursorUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsTypingListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsTypingSignalResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMemberDirectoryListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMessagesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsSystemChannelPublishResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsPinsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ConversationsMessagesInteractionSummaryRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesEditResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesRecallResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesFavoritesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesFavoritesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesReactionsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesReactionsRemoveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesPinResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct MessagesUnpinResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsEnterResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsLeaveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsDissolveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RoomsMessagesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesMembersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesMembersCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesMembersRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesMembersUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsTransferOwnerResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsMembersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsMembersCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsMembersRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesGroupsMembersUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesChannelsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesChannelsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesChannelsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesChannelsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesChannelsAccessRulesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesChannelsAccessRulesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesInvitesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesInvitesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesInvitesRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesBansListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesBansCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SpacesBansRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudUsersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudUsersCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudUsersRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudUsersUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudUsersTokensCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudConversationsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudMessagesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudMessagesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudGroupsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudUsageRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMeRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientDirectConversationsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientGroupConversationsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMessagesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMessagesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMessagesUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMessagesRecallResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsReadResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMembersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMembersCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMembersUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsLeaveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsDissolveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsTransferResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientConversationsPreferencesUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientSyncListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientMeDevicesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientSessionsRevokeResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientLogoutResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudGameRoomsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudGameRoomsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudGameRoomsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudGameRoomsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientGameRoomsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientGameRoomsJoinResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudClientGameRoomsLeaveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsMembersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsMembersCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsMessagesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsMessagesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataChannelsAckResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DataStatsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}
