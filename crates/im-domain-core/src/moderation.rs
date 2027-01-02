//! Content moderation contracts shared by IM send paths and provider adapters.
//!
//! Providers implement [`MessageModerationProvider`] (for example a local
//! keyword policy, a customer moderation endpoint adapter, or an approved
//! vendor SDK wrapper). IM keeps the moderation decision typed, records an
//! audit record for every evaluation, and never stores raw blocked content in
//! audit metadata.

use serde::{Deserialize, Serialize};

pub const MODERATION_BLOCKED_TERMS_ENV: &str = "SDKWORK_IM_MODERATION_BLOCKED_TERMS";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModerationAction {
    Allow,
    Redact,
    Block,
}

impl ModerationAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Redact => "redact",
            Self::Block => "block",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModerationRequest {
    pub tenant_id: String,
    pub organization_id: String,
    pub conversation_id: String,
    pub sender_kind: String,
    pub sender_id: String,
    pub message_type: String,
    pub content: String,
    pub client_message_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModerationDecision {
    pub action: ModerationAction,
    pub categories: Vec<String>,
    pub provider: String,
    pub provider_request_id: Option<String>,
    pub score_millis: Option<u32>,
    pub sanitized_content: Option<String>,
    pub reason_code: Option<String>,
}

impl ModerationDecision {
    pub fn allow(provider: impl Into<String>) -> Self {
        Self {
            action: ModerationAction::Allow,
            categories: Vec::new(),
            provider: provider.into(),
            provider_request_id: None,
            score_millis: None,
            sanitized_content: None,
            reason_code: None,
        }
    }
}

/// Provider boundary for text/content moderation.
pub trait MessageModerationProvider: Send + Sync {
    fn provider_name(&self) -> &str;
    fn evaluate(&self, request: &ModerationRequest) -> Result<ModerationDecision, String>;
}

/// One durable-style moderation audit evidence record. It intentionally stores
/// a hash rather than raw user content so rejected messages do not leak into
/// audit logs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModerationAuditRecord {
    pub tenant_id: String,
    pub organization_id: String,
    pub conversation_id: String,
    pub sender_kind: String,
    pub sender_id: String,
    pub client_message_id: Option<String>,
    pub message_type: String,
    pub action: ModerationAction,
    pub categories: Vec<String>,
    pub provider: String,
    pub provider_request_id: Option<String>,
    pub score_millis: Option<u32>,
    pub reason_code: Option<String>,
    pub content_sha256: String,
    pub occurred_at: String,
}

/// Audit evidence sink. Implementations may persist to audit storage, emit a
/// structured event, or forward to a customer SIEM; failures are surfaced to
/// the sender path so deployments can choose fail-closed versus logged policy.
pub trait ModerationAuditSink: Send + Sync {
    fn record(&self, record: &ModerationAuditRecord) -> Result<(), String>;
}

/// Built-in deterministic keyword policy provider. It is suitable for local
/// development, offline game servers, and as a last-resort local rule layer in
/// front of an external moderation provider adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeywordModerationProvider {
    provider_name: String,
    blocked_terms: Vec<String>,
}

impl KeywordModerationProvider {
    pub fn new(blocked_terms: Vec<String>) -> Self {
        let blocked_terms = blocked_terms
            .into_iter()
            .map(|term| term.trim().to_lowercase())
            .filter(|term| !term.is_empty())
            .collect();
        Self {
            provider_name: "im.keyword_moderation.v1".into(),
            blocked_terms,
        }
    }

    pub fn from_env() -> Option<Self> {
        let raw = std::env::var(MODERATION_BLOCKED_TERMS_ENV).ok()?;
        let terms: Vec<String> = raw
            .split(',')
            .map(str::trim)
            .filter(|term| !term.is_empty())
            .map(str::to_owned)
            .collect();
        if terms.is_empty() {
            return None;
        }
        Some(Self::new(terms))
    }
}

impl MessageModerationProvider for KeywordModerationProvider {
    fn provider_name(&self) -> &str {
        self.provider_name.as_str()
    }

    fn evaluate(&self, request: &ModerationRequest) -> Result<ModerationDecision, String> {
        let lowered = request.content.to_lowercase();
        if self
            .blocked_terms
            .iter()
            .any(|term| !term.is_empty() && lowered.contains(term.as_str()))
        {
            return Ok(ModerationDecision {
                action: ModerationAction::Block,
                categories: vec!["blocked_term".into()],
                provider: self.provider_name.clone(),
                provider_request_id: None,
                score_millis: Some(1_000),
                sanitized_content: None,
                reason_code: Some("blocked_term".into()),
            });
        }
        Ok(ModerationDecision::allow(self.provider_name.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(content: &str) -> ModerationRequest {
        ModerationRequest {
            tenant_id: "100001".into(),
            organization_id: "0".into(),
            conversation_id: "r_room".into(),
            sender_kind: "user".into(),
            sender_id: "p1".into(),
            message_type: "standard".into(),
            content: content.into(),
            client_message_id: Some("client-1".into()),
        }
    }

    #[test]
    fn keyword_provider_blocks_case_insensitive_terms() {
        let provider = KeywordModerationProvider::new(vec!["BadWord".into()]);
        let decision = provider
            .evaluate(&request("hello BADWORD here"))
            .expect("evaluate");
        assert_eq!(decision.action, ModerationAction::Block);
        assert_eq!(decision.categories, vec!["blocked_term".to_string()]);
        assert_eq!(decision.reason_code.as_deref(), Some("blocked_term"));
    }

    #[test]
    fn keyword_provider_allows_clean_content() {
        let provider = KeywordModerationProvider::new(vec!["forbidden".into()]);
        let decision = provider
            .evaluate(&request("gg wp team"))
            .expect("evaluate");
        assert_eq!(decision.action, ModerationAction::Allow);
        assert_eq!(decision.provider, "im.keyword_moderation.v1");
    }
}
