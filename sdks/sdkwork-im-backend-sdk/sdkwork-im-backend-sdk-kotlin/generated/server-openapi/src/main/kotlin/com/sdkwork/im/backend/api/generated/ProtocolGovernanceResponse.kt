package com.sdkwork.im.backend.api.generated

data class ProtocolGovernanceResponse(
    val businessPolicyVocabulary: BusinessPolicyVocabularyResponse,
    val capabilityProfile: CapabilityProfileResponse,
    val effectiveSnapshot: EffectiveProtocolSnapshotResponse,
    val killSwitch: KillSwitchResponse,
    val quotaProfile: QuotaProfileResponse,
    val rolloutPolicy: RolloutPolicyResponse,
    val sdkCompatibilityBaseline: SdkCompatibilityBaselineResponse
)
