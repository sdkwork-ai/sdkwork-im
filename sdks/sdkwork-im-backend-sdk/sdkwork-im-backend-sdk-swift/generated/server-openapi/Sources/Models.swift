import Foundation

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

public struct AuditRecordAnchorRequest: Codable {
    public let recordId: String?
    public let aggregateType: String?
    public let aggregateId: String?
    public let action: String?
    public let payload: String?


    public init(recordId: String? = nil, aggregateType: String? = nil, aggregateId: String? = nil, action: String? = nil, payload: String? = nil) {
        self.recordId = recordId
        self.aggregateType = aggregateType
        self.aggregateId = aggregateId
        self.action = action
        self.payload = payload
    }
}

public struct AuditRecordView: Codable {
    public let tenantId: String?
    public let recordId: String?
    public let auditSeq: String?
    public let aggregateType: String?
    public let aggregateId: String?
    public let action: String?
    public let actorId: String?
    public let actorKind: String?
    public let actorSessionId: String?
    public let payload: String?
    public let recordedAt: String?
    public let chainPrevHash: String?
    public let chainHash: String?


    public init(tenantId: String? = nil, recordId: String? = nil, auditSeq: String? = nil, aggregateType: String? = nil, aggregateId: String? = nil, action: String? = nil, actorId: String? = nil, actorKind: String? = nil, actorSessionId: String? = nil, payload: String? = nil, recordedAt: String? = nil, chainPrevHash: String? = nil, chainHash: String? = nil) {
        self.tenantId = tenantId
        self.recordId = recordId
        self.auditSeq = auditSeq
        self.aggregateType = aggregateType
        self.aggregateId = aggregateId
        self.action = action
        self.actorId = actorId
        self.actorKind = actorKind
        self.actorSessionId = actorSessionId
        self.payload = payload
        self.recordedAt = recordedAt
        self.chainPrevHash = chainPrevHash
        self.chainHash = chainHash
    }
}

public struct AuditRecordListResponse: Codable {
    public let items: [AuditRecordView]?
    public let pageInfo: PageInfo?


    public init(items: [AuditRecordView]? = nil, pageInfo: PageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct AuditChainVerification: Codable {
    public let tenantId: String?
    public let verifiedAt: String?
    public let total: String?
    public let chainHeadHash: String?
    public let chainValid: Bool?


    public init(tenantId: String? = nil, verifiedAt: String? = nil, total: String? = nil, chainHeadHash: String? = nil, chainValid: Bool? = nil) {
        self.tenantId = tenantId
        self.verifiedAt = verifiedAt
        self.total = total
        self.chainHeadHash = chainHeadHash
        self.chainValid = chainValid
    }
}

public struct JournalReplayStatusView: Codable {
    public let status: String?
    public let mode: String?
    public let databaseConfigured: Bool?
    public let journalReady: Bool?
    public let totalCommits: String?
    public let headCommitOffset: String?
    public let latestOccurredAt: String?
    public let detail: String?
    public let generatedAt: String?


    public init(status: String? = nil, mode: String? = nil, databaseConfigured: Bool? = nil, journalReady: Bool? = nil, totalCommits: String? = nil, headCommitOffset: String? = nil, latestOccurredAt: String? = nil, detail: String? = nil, generatedAt: String? = nil) {
        self.status = status
        self.mode = mode
        self.databaseConfigured = databaseConfigured
        self.journalReady = journalReady
        self.totalCommits = totalCommits
        self.headCommitOffset = headCommitOffset
        self.latestOccurredAt = latestOccurredAt
        self.detail = detail
        self.generatedAt = generatedAt
    }
}

public struct RetentionPurgeResponse: Codable {
    public let generatedAt: String?
    public let batchSize: String?
    public let commitJournalDeleted: String?
    public let conversationMessagesDeleted: String?
    public let messageMediaRefsDeleted: String?
    public let outboxEventsDeleted: String?
    public let inboxEventsDeleted: String?
    public let realtimeDeviceEventsDeleted: String?
    public let rtcSessionsDeleted: String?
    public let invitationsDeleted: String?
    public let auditRecordsDeleted: String?


    public init(generatedAt: String? = nil, batchSize: String? = nil, commitJournalDeleted: String? = nil, conversationMessagesDeleted: String? = nil, messageMediaRefsDeleted: String? = nil, outboxEventsDeleted: String? = nil, inboxEventsDeleted: String? = nil, realtimeDeviceEventsDeleted: String? = nil, rtcSessionsDeleted: String? = nil, invitationsDeleted: String? = nil, auditRecordsDeleted: String? = nil) {
        self.generatedAt = generatedAt
        self.batchSize = batchSize
        self.commitJournalDeleted = commitJournalDeleted
        self.conversationMessagesDeleted = conversationMessagesDeleted
        self.messageMediaRefsDeleted = messageMediaRefsDeleted
        self.outboxEventsDeleted = outboxEventsDeleted
        self.inboxEventsDeleted = inboxEventsDeleted
        self.realtimeDeviceEventsDeleted = realtimeDeviceEventsDeleted
        self.rtcSessionsDeleted = rtcSessionsDeleted
        self.invitationsDeleted = invitationsDeleted
        self.auditRecordsDeleted = auditRecordsDeleted
    }
}

public struct ActivateFriendshipRequest: Codable {
    public let directChatId: String?
    public let establishedAt: String?
    public let eventId: String?
    public let friendshipId: String?
    public let initiatorUserId: String?
    public let peerUserId: String?


    public init(directChatId: String? = nil, establishedAt: String? = nil, eventId: String? = nil, friendshipId: String? = nil, initiatorUserId: String? = nil, peerUserId: String? = nil) {
        self.directChatId = directChatId
        self.establishedAt = establishedAt
        self.eventId = eventId
        self.friendshipId = friendshipId
        self.initiatorUserId = initiatorUserId
        self.peerUserId = peerUserId
    }
}

public struct ApplySharedChannelPolicyRequest: Codable {
    public let appliedAt: String?
    public let channelId: String?
    public let connectionId: String?
    public let conversationId: String?
    public let eventId: String?
    public let historyVisibility: String?
    public let policyId: String?
    public let policyVersion: String?


    public init(appliedAt: String? = nil, channelId: String? = nil, connectionId: String? = nil, conversationId: String? = nil, eventId: String? = nil, historyVisibility: String? = nil, policyId: String? = nil, policyVersion: String? = nil) {
        self.appliedAt = appliedAt
        self.channelId = channelId
        self.connectionId = connectionId
        self.conversationId = conversationId
        self.eventId = eventId
        self.historyVisibility = historyVisibility
        self.policyId = policyId
        self.policyVersion = policyVersion
    }
}

public struct BindDirectChatRequest: Codable {
    public let boundAt: String?
    public let conversationId: String?
    public let directChatId: String?
    public let eventId: String?
    public let leftActorId: String?
    public let rightActorId: String?


    public init(boundAt: String? = nil, conversationId: String? = nil, directChatId: String? = nil, eventId: String? = nil, leftActorId: String? = nil, rightActorId: String? = nil) {
        self.boundAt = boundAt
        self.conversationId = conversationId
        self.directChatId = directChatId
        self.eventId = eventId
        self.leftActorId = leftActorId
        self.rightActorId = rightActorId
    }
}

public struct BindExternalMemberLinkRequest: Codable {
    public let connectionId: String?
    public let eventId: String?
    public let externalDisplayName: String?
    public let externalMemberId: String?
    public let linkId: String?
    public let linkedAt: String?
    public let localActorId: String?
    public let localActorKind: String?


    public init(connectionId: String? = nil, eventId: String? = nil, externalDisplayName: String? = nil, externalMemberId: String? = nil, linkId: String? = nil, linkedAt: String? = nil, localActorId: String? = nil, localActorKind: String? = nil) {
        self.connectionId = connectionId
        self.eventId = eventId
        self.externalDisplayName = externalDisplayName
        self.externalMemberId = externalMemberId
        self.linkId = linkId
        self.linkedAt = linkedAt
        self.localActorId = localActorId
        self.localActorKind = localActorKind
    }
}

public struct BlockUserRequest: Codable {
    public let blockId: String?
    public let blockedUserId: String?
    public let blockerUserId: String?
    public let directChatId: String?
    public let effectiveAt: String?
    public let eventId: String?
    public let expiresAt: String?
    public let scope: String?


    public init(blockId: String? = nil, blockedUserId: String? = nil, blockerUserId: String? = nil, directChatId: String? = nil, effectiveAt: String? = nil, eventId: String? = nil, expiresAt: String? = nil, scope: String? = nil) {
        self.blockId = blockId
        self.blockedUserId = blockedUserId
        self.blockerUserId = blockerUserId
        self.directChatId = directChatId
        self.effectiveAt = effectiveAt
        self.eventId = eventId
        self.expiresAt = expiresAt
        self.scope = scope
    }
}

public struct BusinessPolicyVocabularyResponse: Codable {
    public let capabilityFlagsField: String?
    public let historyVisibilityField: String?
    public let historyVisibilityModes: [String]?
    public let policyVersionField: String?
    public let retentionPolicyRefField: String?
    public let retentionPolicyScopes: [String]?


    public init(capabilityFlagsField: String? = nil, historyVisibilityField: String? = nil, historyVisibilityModes: [String]? = nil, policyVersionField: String? = nil, retentionPolicyRefField: String? = nil, retentionPolicyScopes: [String]? = nil) {
        self.capabilityFlagsField = capabilityFlagsField
        self.historyVisibilityField = historyVisibilityField
        self.historyVisibilityModes = historyVisibilityModes
        self.policyVersionField = policyVersionField
        self.retentionPolicyRefField = retentionPolicyRefField
        self.retentionPolicyScopes = retentionPolicyScopes
    }
}

public struct CapabilityProfileResponse: Codable {
    public let enabledCapabilities: [String]?
    public let experimentalCapabilities: [String]?
    public let profileId: String?
    public let releaseChannel: String?


    public init(enabledCapabilities: [String]? = nil, experimentalCapabilities: [String]? = nil, profileId: String? = nil, releaseChannel: String? = nil) {
        self.enabledCapabilities = enabledCapabilities
        self.experimentalCapabilities = experimentalCapabilities
        self.profileId = profileId
        self.releaseChannel = releaseChannel
    }
}

public struct ClientCompatibilityResponse: Codable {
    public let blockedExperimentalCapabilities: [String]?
    public let clientType: String?
    public let minimumProtocolVersion: String?
    public let supportedBindings: [String]?
    public let supportedCapabilities: [String]?
    public let supportedCodecs: [String]?


    public init(blockedExperimentalCapabilities: [String]? = nil, clientType: String? = nil, minimumProtocolVersion: String? = nil, supportedBindings: [String]? = nil, supportedCapabilities: [String]? = nil, supportedCodecs: [String]? = nil) {
        self.blockedExperimentalCapabilities = blockedExperimentalCapabilities
        self.clientType = clientType
        self.minimumProtocolVersion = minimumProtocolVersion
        self.supportedBindings = supportedBindings
        self.supportedCapabilities = supportedCapabilities
        self.supportedCodecs = supportedCodecs
    }
}

public struct EffectiveProtocolSnapshotResponse: Codable {
    public let allowedBindings: [String]?
    public let allowedCodecs: [String]?
    public let enabledCapabilities: [String]?
    public let killSwitchActive: Bool?
    public let precedence_: [String]?
    public let protocolVersion: String?
    public let quotaProfileId: String?
    public let releaseChannel: String?


    public init(allowedBindings: [String]? = nil, allowedCodecs: [String]? = nil, enabledCapabilities: [String]? = nil, killSwitchActive: Bool? = nil, precedence_: [String]? = nil, protocolVersion: String? = nil, quotaProfileId: String? = nil, releaseChannel: String? = nil) {
        self.allowedBindings = allowedBindings
        self.allowedCodecs = allowedCodecs
        self.enabledCapabilities = enabledCapabilities
        self.killSwitchActive = killSwitchActive
        self.precedence_ = precedence_
        self.protocolVersion = protocolVersion
        self.quotaProfileId = quotaProfileId
        self.releaseChannel = releaseChannel
    }
}

public struct EstablishExternalConnectionRequest: Codable {
    public let connectionId: String?
    public let connectionKind: String?
    public let establishedAt: String?
    public let eventId: String?
    public let externalOrgName: String?
    public let externalTenantId: String?


    public init(connectionId: String? = nil, connectionKind: String? = nil, establishedAt: String? = nil, eventId: String? = nil, externalOrgName: String? = nil, externalTenantId: String? = nil) {
        self.connectionId = connectionId
        self.connectionKind = connectionKind
        self.establishedAt = establishedAt
        self.eventId = eventId
        self.externalOrgName = externalOrgName
        self.externalTenantId = externalTenantId
    }
}

public struct KillSwitchResponse: Codable {
    public let active: Bool?
    public let disabledBindings: [String]?
    public let disabledCapabilities: [String]?
    public let disabledCodecs: [String]?
    public let reason: String?
    public let ruleId: String?


    public init(active: Bool? = nil, disabledBindings: [String]? = nil, disabledCapabilities: [String]? = nil, disabledCodecs: [String]? = nil, reason: String? = nil, ruleId: String? = nil) {
        self.active = active
        self.disabledBindings = disabledBindings
        self.disabledCapabilities = disabledCapabilities
        self.disabledCodecs = disabledCodecs
        self.reason = reason
        self.ruleId = ruleId
    }
}

public struct MigrateRoutesRequest: Codable {
    public let targetNodeId: String?


    public init(targetNodeId: String? = nil) {
        self.targetNodeId = targetNodeId
    }
}

public struct ProtocolGovernanceResponse: Codable {
    public let businessPolicyVocabulary: BusinessPolicyVocabularyResponse?
    public let capabilityProfile: CapabilityProfileResponse?
    public let effectiveSnapshot: EffectiveProtocolSnapshotResponse?
    public let killSwitch: KillSwitchResponse?
    public let quotaProfile: QuotaProfileResponse?
    public let rolloutPolicy: RolloutPolicyResponse?
    public let sdkCompatibilityBaseline: SdkCompatibilityBaselineResponse?


    public init(businessPolicyVocabulary: BusinessPolicyVocabularyResponse? = nil, capabilityProfile: CapabilityProfileResponse? = nil, effectiveSnapshot: EffectiveProtocolSnapshotResponse? = nil, killSwitch: KillSwitchResponse? = nil, quotaProfile: QuotaProfileResponse? = nil, rolloutPolicy: RolloutPolicyResponse? = nil, sdkCompatibilityBaseline: SdkCompatibilityBaselineResponse? = nil) {
        self.businessPolicyVocabulary = businessPolicyVocabulary
        self.capabilityProfile = capabilityProfile
        self.effectiveSnapshot = effectiveSnapshot
        self.killSwitch = killSwitch
        self.quotaProfile = quotaProfile
        self.rolloutPolicy = rolloutPolicy
        self.sdkCompatibilityBaseline = sdkCompatibilityBaseline
    }
}

public struct ProtocolRegistryResponse: Codable {
    public let bindings: [String]?
    public let codecs: [String]?
    public let compatibilityMatrix: [ClientCompatibilityResponse]?
    public let protocolVersion: String?
    public let schemas: [ProtocolSchemaResponse]?


    public init(bindings: [String]? = nil, codecs: [String]? = nil, compatibilityMatrix: [ClientCompatibilityResponse]? = nil, protocolVersion: String? = nil, schemas: [ProtocolSchemaResponse]? = nil) {
        self.bindings = bindings
        self.codecs = codecs
        self.compatibilityMatrix = compatibilityMatrix
        self.protocolVersion = protocolVersion
        self.schemas = schemas
    }
}

public struct ProtocolSchemaResponse: Codable {
    public let bindingProtocols: [String]?
    public let kind: String?
    public let requiredCapabilities: [String]?
    public let schema: String?
    public let stage: String?
    public let supportedConsumers: [String]?


    public init(bindingProtocols: [String]? = nil, kind: String? = nil, requiredCapabilities: [String]? = nil, schema: String? = nil, stage: String? = nil, supportedConsumers: [String]? = nil) {
        self.bindingProtocols = bindingProtocols
        self.kind = kind
        self.requiredCapabilities = requiredCapabilities
        self.schema = schema
        self.stage = stage
        self.supportedConsumers = supportedConsumers
    }
}

public struct ProviderBindingCommitResponse: Codable {

    public init() {}
}

public struct ProviderPolicyRollbackRequest: Codable {
    public let targetVersion: String?


    public init(targetVersion: String? = nil) {
        self.targetVersion = targetVersion
    }
}

public struct ProviderRegistrySnapshotResponse: Codable {

    public init() {}
}

public struct QuotaProfileResponse: Codable {
    public let maxConcurrentSessionsPerTenant: String?
    public let maxInflightMessages: String?
    public let maxPayloadBytes: String?
    public let maxSubscriptionsPerSession: String?
    public let profileId: String?


    public init(maxConcurrentSessionsPerTenant: String? = nil, maxInflightMessages: String? = nil, maxPayloadBytes: String? = nil, maxSubscriptionsPerSession: String? = nil, profileId: String? = nil) {
        self.maxConcurrentSessionsPerTenant = maxConcurrentSessionsPerTenant
        self.maxInflightMessages = maxInflightMessages
        self.maxPayloadBytes = maxPayloadBytes
        self.maxSubscriptionsPerSession = maxSubscriptionsPerSession
        self.profileId = profileId
    }
}

public struct RolloutPolicyResponse: Codable {
    public let cellSelector: String?
    public let operatorOverride: Bool?
    public let policyId: String?
    public let regionSelector: String?
    public let releaseChannel: String?
    public let tenantAllowlist: [String]?
    public let trafficPercent: String?


    public init(cellSelector: String? = nil, operatorOverride: Bool? = nil, policyId: String? = nil, regionSelector: String? = nil, releaseChannel: String? = nil, tenantAllowlist: [String]? = nil, trafficPercent: String? = nil) {
        self.cellSelector = cellSelector
        self.operatorOverride = operatorOverride
        self.policyId = policyId
        self.regionSelector = regionSelector
        self.releaseChannel = releaseChannel
        self.tenantAllowlist = tenantAllowlist
        self.trafficPercent = trafficPercent
    }
}

public struct RouteMigrationResult: Codable {
    public let migratedRouteCount: String?
    public let sourceDrainStatus: String?
    public let sourceNodeId: String?
    public let sourceRebalanceState: String?
    public let targetDrainStatus: String?
    public let targetNodeId: String?
    public let targetRebalanceState: String?


    public init(migratedRouteCount: String? = nil, sourceDrainStatus: String? = nil, sourceNodeId: String? = nil, sourceRebalanceState: String? = nil, targetDrainStatus: String? = nil, targetNodeId: String? = nil, targetRebalanceState: String? = nil) {
        self.migratedRouteCount = migratedRouteCount
        self.sourceDrainStatus = sourceDrainStatus
        self.sourceNodeId = sourceNodeId
        self.sourceRebalanceState = sourceRebalanceState
        self.targetDrainStatus = targetDrainStatus
        self.targetNodeId = targetNodeId
        self.targetRebalanceState = targetRebalanceState
    }
}

public struct RouteNodeLifecycle: Codable {
    public let drainStatus: String?
    public let nodeId: String?
    public let ownedRouteCount: String?
    public let rebalanceState: String?


    public init(drainStatus: String? = nil, nodeId: String? = nil, ownedRouteCount: String? = nil, rebalanceState: String? = nil) {
        self.drainStatus = drainStatus
        self.nodeId = nodeId
        self.ownedRouteCount = ownedRouteCount
        self.rebalanceState = rebalanceState
    }
}

public struct SdkCompatibilityBaselineResponse: Codable {
    public let appSdkFamily: String?
    public let backendSdkFamily: String?
    public let imSdkFamily: String?
    public let rtcSdkFamily: String?
    public let matrixClientTypes: [String]?
    public let protocolGovernancePath: String?
    public let protocolRegistryPath: String?


    public init(appSdkFamily: String? = nil, backendSdkFamily: String? = nil, imSdkFamily: String? = nil, rtcSdkFamily: String? = nil, matrixClientTypes: [String]? = nil, protocolGovernancePath: String? = nil, protocolRegistryPath: String? = nil) {
        self.appSdkFamily = appSdkFamily
        self.backendSdkFamily = backendSdkFamily
        self.imSdkFamily = imSdkFamily
        self.rtcSdkFamily = rtcSdkFamily
        self.matrixClientTypes = matrixClientTypes
        self.protocolGovernancePath = protocolGovernancePath
        self.protocolRegistryPath = protocolRegistryPath
    }
}

public struct AcceptFriendRequestRequest: Codable {
    public let acceptedAt: String?
    public let acceptedByUserId: String?
    public let eventId: String?


    public init(acceptedAt: String? = nil, acceptedByUserId: String? = nil, eventId: String? = nil) {
        self.acceptedAt = acceptedAt
        self.acceptedByUserId = acceptedByUserId
        self.eventId = eventId
    }
}

public struct DeclineFriendRequestRequest: Codable {
    public let declinedAt: String?
    public let declinedByUserId: String?
    public let eventId: String?


    public init(declinedAt: String? = nil, declinedByUserId: String? = nil, eventId: String? = nil) {
        self.declinedAt = declinedAt
        self.declinedByUserId = declinedByUserId
        self.eventId = eventId
    }
}

public struct CancelFriendRequestRequest: Codable {
    public let canceledAt: String?
    public let canceledByUserId: String?
    public let eventId: String?


    public init(canceledAt: String? = nil, canceledByUserId: String? = nil, eventId: String? = nil) {
        self.canceledAt = canceledAt
        self.canceledByUserId = canceledByUserId
        self.eventId = eventId
    }
}

public struct RemoveFriendshipRequest: Codable {
    public let eventId: String?
    public let removedAt: String?
    public let removedByUserId: String?


    public init(eventId: String? = nil, removedAt: String? = nil, removedByUserId: String? = nil) {
        self.eventId = eventId
        self.removedAt = removedAt
        self.removedByUserId = removedByUserId
    }
}

public struct SocialDirectChatCommitResponse: Codable {

    public init() {}
}

public struct SocialDirectChatSnapshotResponse: Codable {

    public init() {}
}

public struct SocialExternalConnectionCommitResponse: Codable {

    public init() {}
}

public struct SocialExternalConnectionSnapshotResponse: Codable {

    public init() {}
}

public struct SocialExternalMemberLinkCommitResponse: Codable {

    public init() {}
}

public struct SocialExternalMemberLinkSnapshotResponse: Codable {

    public init() {}
}

public struct SocialFriendRequestCommitResponse: Codable {

    public init() {}
}

public struct SocialFriendRequestSnapshotResponse: Codable {

    public init() {}
}

public struct SocialFriendRequestInventoryItem: Codable {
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

public struct SocialFriendRequestInventoryPageData: Codable {
    public let items: [SocialFriendRequestInventoryItem]?
    public let pageInfo: PageInfo?


    public init(items: [SocialFriendRequestInventoryItem]? = nil, pageInfo: PageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct SocialFriendshipCommitResponse: Codable {

    public init() {}
}

public struct SocialFriendshipSnapshotResponse: Codable {

    public init() {}
}

public struct SocialRuntimeRepairResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelPolicyCommitResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelPolicySnapshotResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncDeadLetterRequeueResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncDeadLetterTargetedRequeueRequest: Codable {
    public let requestKeys: [String]?


    public init(requestKeys: [String]? = nil) {
        self.requestKeys = requestKeys
    }
}

public struct SocialSharedChannelSyncDeadLetterTargetedRequeueResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncPendingClaimResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncPendingReleaseResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncPendingStaleReclaimResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncPendingTakeoverResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncPendingTargetedClaimRequest: Codable {
    public let requestKeys: [String]?


    public init(requestKeys: [String]? = nil) {
        self.requestKeys = requestKeys
    }
}

public struct SocialSharedChannelSyncPendingTargetedReleaseRequest: Codable {
    public let requestKeys: [String]?


    public init(requestKeys: [String]? = nil) {
        self.requestKeys = requestKeys
    }
}

public struct SocialSharedChannelSyncPendingTargetedTakeoverRequest: Codable {
    public let allowLegacyUntracked: Bool?
    public let requestKeys: [String]?


    public init(allowLegacyUntracked: Bool? = nil, requestKeys: [String]? = nil) {
        self.allowLegacyUntracked = allowLegacyUntracked
        self.requestKeys = requestKeys
    }
}

public struct SocialSharedChannelSyncRepairResponse: Codable {

    public init() {}
}

public struct SocialSharedChannelSyncTargetedRepublishRequest: Codable {
    public let requestKeys: [String]?


    public init(requestKeys: [String]? = nil) {
        self.requestKeys = requestKeys
    }
}

public struct SocialSharedChannelSyncTargetedRepublishResponse: Codable {

    public init() {}
}

public struct SocialUserBlockCommitResponse: Codable {

    public init() {}
}

public struct SocialUserBlockSnapshotResponse: Codable {

    public init() {}
}

public struct SubmitFriendRequestRequest: Codable {
    public let eventId: String?
    public let requestMessage: String?
    public let requestedAt: String?
    public let requesterUserId: String?
    public let targetUserId: String?


    public init(eventId: String? = nil, requestMessage: String? = nil, requestedAt: String? = nil, requesterUserId: String? = nil, targetUserId: String? = nil) {
        self.eventId = eventId
        self.requestMessage = requestMessage
        self.requestedAt = requestedAt
        self.requesterUserId = requesterUserId
        self.targetUserId = targetUserId
    }
}

public struct UpsertProviderBindingPolicyRequest: Codable {
    public let domain: String?
    public let expectedBaseVersion: String?
    public let pluginId: String?
    public let tenantId: String?


    public init(domain: String? = nil, expectedBaseVersion: String? = nil, pluginId: String? = nil, tenantId: String? = nil) {
        self.domain = domain
        self.expectedBaseVersion = expectedBaseVersion
        self.pluginId = pluginId
        self.tenantId = tenantId
    }
}

public struct LagItem: Codable {
    public let component: String?
    public let scopeId: String?
    public let currentOffset: String?
    public let committedOffset: String?
    public let lag: String?


    public init(component: String? = nil, scopeId: String? = nil, currentOffset: String? = nil, committedOffset: String? = nil, lag: String? = nil) {
        self.component = component
        self.scopeId = scopeId
        self.currentOffset = currentOffset
        self.committedOffset = committedOffset
        self.lag = lag
    }
}

public struct ProviderBindingItem: Codable {
    public let domain: String?
    public let defaultPluginId: String?
    public let selectedPluginId: String?
    public let selectionSource: String?
    public let tenantOverrideAllowed: Bool?


    public init(domain: String? = nil, defaultPluginId: String? = nil, selectedPluginId: String? = nil, selectionSource: String? = nil, tenantOverrideAllowed: Bool? = nil) {
        self.domain = domain
        self.defaultPluginId = defaultPluginId
        self.selectedPluginId = selectedPluginId
        self.selectionSource = selectionSource
        self.tenantOverrideAllowed = tenantOverrideAllowed
    }
}

public struct ProviderBindingSnapshot: Codable {
    public let status: String?
    public let interfaceVersion: String?
    public let tenantId: String?
    public let effectiveBindings: [ProviderBindingItem]?
    public let precedence_: [String]?


    public init(status: String? = nil, interfaceVersion: String? = nil, tenantId: String? = nil, effectiveBindings: [ProviderBindingItem]? = nil, precedence_: [String]? = nil) {
        self.status = status
        self.interfaceVersion = interfaceVersion
        self.tenantId = tenantId
        self.effectiveBindings = effectiveBindings
        self.precedence_ = precedence_
    }
}

public struct ProviderBindingDriftItem: Codable {
    public let tenantId: String?
    public let domain: String?
    public let baselineSelectedPluginId: String?
    public let selectedPluginId: String?
    public let baselineSelectionSource: String?
    public let selectionSource: String?
    public let driftKind: String?


    public init(tenantId: String? = nil, domain: String? = nil, baselineSelectedPluginId: String? = nil, selectedPluginId: String? = nil, baselineSelectionSource: String? = nil, selectionSource: String? = nil, driftKind: String? = nil) {
        self.tenantId = tenantId
        self.domain = domain
        self.baselineSelectedPluginId = baselineSelectedPluginId
        self.selectedPluginId = selectedPluginId
        self.baselineSelectionSource = baselineSelectionSource
        self.selectionSource = selectionSource
        self.driftKind = driftKind
    }
}

public struct LagPageData: Codable {
    public let items: [LagItem]?
    public let pageInfo: PageInfo?


    public init(items: [LagItem]? = nil, pageInfo: PageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct ProviderBindingSnapshotPageData: Codable {
    public let items: [ProviderBindingSnapshot]?
    public let pageInfo: PageInfo?


    public init(items: [ProviderBindingSnapshot]? = nil, pageInfo: PageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct ProviderBindingDriftPageData: Codable {
    public let items: [ProviderBindingDriftItem]?
    public let pageInfo: PageInfo?


    public init(items: [ProviderBindingDriftItem]? = nil, pageInfo: PageInfo? = nil) {
        self.items = items
        self.pageInfo = pageInfo
    }
}

public struct LagListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProviderBindingSnapshotListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProviderBindingDriftListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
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

public struct CloudCreateApplicationRequest: Codable {
    public let appKey: String?
    public let name: String?
    public let description: String?
    public let iconUrl: String?
    public let appType: String?
    public let settings: [String: Any]?


    public init(appKey: String? = nil, name: String? = nil, description: String? = nil, iconUrl: String? = nil, appType: String? = nil, settings: [String: Any]? = nil) {
        self.appKey = appKey
        self.name = name
        self.description = description
        self.iconUrl = iconUrl
        self.appType = appType
        self.settings = settings
    }
}

public struct CloudUpdateApplicationRequest: Codable {
    public let name: String?
    public let description: String?
    public let iconUrl: String?
    public let appType: String?
    public let status: String?
    public let settings: [String: Any]?


    public init(name: String? = nil, description: String? = nil, iconUrl: String? = nil, appType: String? = nil, status: String? = nil, settings: [String: Any]? = nil) {
        self.name = name
        self.description = description
        self.iconUrl = iconUrl
        self.appType = appType
        self.status = status
        self.settings = settings
    }
}

public struct CloudEnvironment: Codable {
    public let environment: String?
    public let status: String?
    public let settings: [String: Any]?
    public let createdAt: String?
    public let updatedAt: String?


    public init(environment: String? = nil, status: String? = nil, settings: [String: Any]? = nil, createdAt: String? = nil, updatedAt: String? = nil) {
        self.environment = environment
        self.status = status
        self.settings = settings
        self.createdAt = createdAt
        self.updatedAt = updatedAt
    }
}

public struct CloudApplication: Codable {
    public let applicationId: String?
    public let appKey: String?
    public let name: String?
    public let description: String?
    public let iconUrl: String?
    public let appType: String?
    public let status: String?
    public let environments: [CloudEnvironment]?
    public let createdBy: String?
    public let createdAt: String?
    public let updatedAt: String?
    public let disabledAt: String?


    public init(applicationId: String? = nil, appKey: String? = nil, name: String? = nil, description: String? = nil, iconUrl: String? = nil, appType: String? = nil, status: String? = nil, environments: [CloudEnvironment]? = nil, createdBy: String? = nil, createdAt: String? = nil, updatedAt: String? = nil, disabledAt: String? = nil) {
        self.applicationId = applicationId
        self.appKey = appKey
        self.name = name
        self.description = description
        self.iconUrl = iconUrl
        self.appType = appType
        self.status = status
        self.environments = environments
        self.createdBy = createdBy
        self.createdAt = createdAt
        self.updatedAt = updatedAt
        self.disabledAt = disabledAt
    }
}

public struct CloudCreateCredentialRequest: Codable {
    public let kind: String?
    public let name: String?
    public let scopes: [String]?
    public let expiresAt: String?


    public init(kind: String? = nil, name: String? = nil, scopes: [String]? = nil, expiresAt: String? = nil) {
        self.kind = kind
        self.name = name
        self.scopes = scopes
        self.expiresAt = expiresAt
    }
}

public struct CloudCredential: Codable {
    public let credentialId: String?
    public let applicationId: String?
    public let environment: String?
    public let kind: String?
    public let name: String?
    public let secretPrefix: String?
    public let scopes: [String]?
    public let status: String?
    public let createdBy: String?
    public let createdAt: String?
    public let lastUsedAt: String?
    public let expiresAt: String?
    public let revokedAt: String?


    public init(credentialId: String? = nil, applicationId: String? = nil, environment: String? = nil, kind: String? = nil, name: String? = nil, secretPrefix: String? = nil, scopes: [String]? = nil, status: String? = nil, createdBy: String? = nil, createdAt: String? = nil, lastUsedAt: String? = nil, expiresAt: String? = nil, revokedAt: String? = nil) {
        self.credentialId = credentialId
        self.applicationId = applicationId
        self.environment = environment
        self.kind = kind
        self.name = name
        self.secretPrefix = secretPrefix
        self.scopes = scopes
        self.status = status
        self.createdBy = createdBy
        self.createdAt = createdAt
        self.lastUsedAt = lastUsedAt
        self.expiresAt = expiresAt
        self.revokedAt = revokedAt
    }
}

public struct CloudCredentialSecret: Codable {
    public let credential: CloudCredential?
    public let secret: String?


    public init(credential: CloudCredential? = nil, secret: String? = nil) {
        self.credential = credential
        self.secret = secret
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

public struct CloudCredentialRotation: Codable {
    public let accepted: Bool?
    public let resourceId: String?
    public let status: String?
    public let credential: CloudCredential?
    public let secret: String?


    public init(accepted: Bool? = nil, resourceId: String? = nil, status: String? = nil, credential: CloudCredential? = nil, secret: String? = nil) {
        self.accepted = accepted
        self.resourceId = resourceId
        self.status = status
        self.credential = credential
        self.secret = secret
    }
}

public struct SdkWorkResourceData: Codable {
    public let item: [String: Any]?


    public init(item: [String: Any]? = nil) {
        self.item = item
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

public struct SdkWorkResourceResponse: Codable {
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

public struct HealthRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ClusterRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RuntimeDirRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct DiagnosticsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ReplayStatusRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct RetentionPurgePostResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct AuditRecordsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct AuditRecordsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct AuditExportRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct VerifyRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct GovernanceRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct NodesActivateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct NodesDrainResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct NodesRoutesMigrateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProtocolGovernanceRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProtocolRegistryRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProviderPoliciesListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProviderPoliciesPreviewResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProviderPoliciesRollbackResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ProviderRegistryRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ControlProviderBindingsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct ControlProviderBindingsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialDirectChatsBindingsCreateResponse201: Codable {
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

public struct SocialExternalConnectionsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialExternalConnectionsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialExternalMemberLinksCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialExternalMemberLinksRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendRequestsListResponse: Codable {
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

public struct SocialFriendRequestsRetrieveResponse: Codable {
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

public struct SocialFriendshipsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialFriendshipsRetrieveResponse: Codable {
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

public struct SocialRuntimeClaimPendingSharedChannelSyncTargetedCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeReclaimStalePendingSharedChannelSyncCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeReleasePendingSharedChannelSyncTargetedCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeRepairDerivedSnapshotCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeRepairSharedChannelSyncCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeRepublishPendingSharedChannelSyncTargetedCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeRequeueDeadLetterSharedChannelSyncCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeRequeueDeadLetterSharedChannelSyncTargetedCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialRuntimeTakeoverPendingSharedChannelSyncTargetedCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialSharedChannelPoliciesCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct SocialSharedChannelPoliciesRetrieveResponse: Codable {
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

public struct SocialUserBlocksRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendApplicationsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendApplicationsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendApplicationsRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendApplicationsUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendEnvironmentsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendCredentialsListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendCredentialsCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendCredentialsRevokeResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendCredentialsRotateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendUsersListResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendUsersCreateResponse201: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendUsersRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendUsersUpdateResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}

public struct CloudBackendUsageRetrieveResponse: Codable {
    public let code: Int?
    public let data: Any?
    public let traceId: String?


    public init(code: Int? = nil, data: Any? = nil, traceId: String? = nil) {
        self.code = code
        self.data = data
        self.traceId = traceId
    }
}
