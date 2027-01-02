//! PostgreSQL pool ownership and shared plumbing for the IM Cloud service.
//!
//! A process installs one shared IM PostgreSQL pool during bootstrap
//! (`sdkwork_im_database_pool`). The cloud service reuses that pool; it never
//! opens a second long-lived pool of its own. The URL builder exists for
//! integration tests only.

use std::sync::Arc;

use r2d2::PooledConnection;
use r2d2_postgres::PostgresConnectionManager;
use postgres_native_tls::MakeTlsConnector;

use crate::error::{CloudError, CloudErrorKind};
use crate::model::{
    AdminScope, AppScope, ConversationCursor, IdCursor, UserScope, is_cloud_environment,
};
use sdkwork_utils_rust::{base64url_decode, base64url_encode};

pub type CloudConnectionManager = PostgresConnectionManager<MakeTlsConnector>;
pub type CloudPgPool = r2d2::Pool<CloudConnectionManager>;
pub type CloudPgConnection = PooledConnection<CloudConnectionManager>;

#[derive(Clone)]
pub struct CloudService {
    pool: Arc<CloudPoolHolder>,
    moderation: Arc<CloudModerationRuntime>,
}

struct CloudModerationRuntime {
    provider: Option<Arc<dyn im_domain_core::moderation::MessageModerationProvider>>,
    audit_sink: Arc<dyn im_domain_core::moderation::ModerationAuditSink>,
}

struct CloudModerationAuditSink;

impl im_domain_core::moderation::ModerationAuditSink for CloudModerationAuditSink {
    fn record(
        &self,
        record: &im_domain_core::moderation::ModerationAuditRecord,
    ) -> Result<(), String> {
        tracing::info!(
            target: "sdkwork.im.cloud",
            tenant_id = %record.tenant_id,
            organization_id = %record.organization_id,
            conversation_id = %record.conversation_id,
            sender_kind = %record.sender_kind,
            sender_id = %record.sender_id,
            message_type = %record.message_type,
            action = record.action.as_str(),
            provider = %record.provider,
            reason_code = record.reason_code.as_deref().unwrap_or(""),
            content_sha256 = %record.content_sha256,
            "im.message.moderation"
        );
        Ok(())
    }
}

impl CloudModerationRuntime {
    fn from_env() -> Self {
        use im_domain_core::moderation::{
            KeywordModerationProvider, MessageModerationProvider,
        };
        let provider = KeywordModerationProvider::from_env().map(|provider| {
            let provider: Arc<dyn MessageModerationProvider> = Arc::new(provider);
            provider
        });
        Self {
            provider,
            audit_sink: Arc::new(CloudModerationAuditSink),
        }
    }
}

/// Holds the one process pool. `postgres::Client` owns a nested current-thread
/// runtime; dropping such a client from a Tokio worker thread panics with
/// "cannot start a runtime from within a runtime". Pool teardown therefore
/// happens on a plain OS thread when the last service handle is dropped.
struct CloudPoolHolder {
    pool: Option<CloudPgPool>,
}

impl Drop for CloudPoolHolder {
    fn drop(&mut self) {
        let Some(pool) = self.pool.take() else {
            return;
        };
        if tokio::runtime::Handle::try_current().is_ok() {
            let _ = std::thread::Builder::new()
                .name("im-cloud-pool-drop".to_owned())
                .spawn(move || drop(pool))
                .map(|handle| handle.join());
        } else {
            drop(pool);
        }
    }
}

impl CloudService {
    pub fn from_pool(pool: CloudPgPool) -> Self {
        Self {
            pool: Arc::new(CloudPoolHolder { pool: Some(pool) }),
            moderation: Arc::new(CloudModerationRuntime::from_env()),
        }
    }

    pub fn with_message_moderation(
        mut self,
        provider: Arc<dyn im_domain_core::moderation::MessageModerationProvider>,
    ) -> Self {
        Arc::get_mut(&mut self.moderation)
            .expect("cloud moderation configuration requires a unique service")
            .provider = Some(provider);
        self
    }

    pub fn with_moderation_audit_sink(
        mut self,
        sink: Arc<dyn im_domain_core::moderation::ModerationAuditSink>,
    ) -> Self {
        Arc::get_mut(&mut self.moderation)
            .expect("cloud moderation configuration requires a unique service")
            .audit_sink = sink;
        self
    }

    pub(crate) fn moderate_message(
        &self,
        request: &im_domain_core::moderation::ModerationRequest,
    ) -> Result<im_domain_core::moderation::ModerationDecision, CloudError> {
        let Some(provider) = self.moderation.provider.as_ref() else {
            return Ok(im_domain_core::moderation::ModerationDecision::allow(
                "disabled",
            ));
        };
        let decision = provider.evaluate(request).map_err(|error| {
            CloudError::unavailable(format!("message moderation provider is unavailable: {error}"))
        })?;
        let record = im_domain_core::moderation::ModerationAuditRecord {
            tenant_id: request.tenant_id.clone(),
            organization_id: request.organization_id.clone(),
            conversation_id: request.conversation_id.clone(),
            sender_kind: request.sender_kind.clone(),
            sender_id: request.sender_id.clone(),
            client_message_id: request.client_message_id.clone(),
            message_type: request.message_type.clone(),
            action: decision.action,
            categories: decision.categories.clone(),
            provider: decision.provider.clone(),
            provider_request_id: decision.provider_request_id.clone(),
            score_millis: decision.score_millis,
            reason_code: decision.reason_code.clone(),
            content_sha256: sdkwork_utils_rust::sha256_hash(request.content.as_bytes()),
            occurred_at: chrono::Utc::now().to_rfc3339(),
        };
        self.moderation
            .audit_sink
            .record(&record)
            .map_err(|error| {
                CloudError::unavailable(format!(
                    "message moderation audit sink is unavailable: {error}"
                ))
            })?;
        Ok(decision)
    }

    /// Uses the process-shared IM PostgreSQL pool installed by the API assembly.
    pub fn from_env() -> Result<Self, String> {
        let pool = sdkwork_im_database_pool::clone_shared_im_postgres_r2d2_pool().ok_or_else(
            || {
                "IM process PostgreSQL pool is not installed; bootstrap the shared IM database pools before mounting the IM Cloud routes"
                    .to_owned()
            },
        )?;
        Ok(Self::from_pool(pool))
    }

    /// Builds a dedicated pool for integration tests and local diagnostics.
    /// Production processes MUST go through [`CloudService::from_env`].
    pub fn from_database_url(database_url: &str) -> Result<Self, CloudError> {
        verify_production_sslmode(database_url)?;
        let mut pg_config: postgres::Config = database_url.parse().map_err(|error| {
            CloudError::bad_request(format!("invalid PostgreSQL connection URL: {error}"))
        })?;
        let startup_options = sdkwork_im_database_pool::im_postgres_startup_options()
            .map_err(CloudError::internal)?;
        if !startup_options.is_empty() {
            pg_config.options(&startup_options);
        }
        let connector = native_tls::TlsConnector::builder()
            .build()
            .map_err(|error| CloudError::internal(format!("TLS connector failed: {error}")))?;
        let tls = MakeTlsConnector::new(connector);
        let manager = PostgresConnectionManager::new(pg_config, tls);
        let pool = r2d2::Pool::builder()
            .max_size(8)
            .min_idle(Some(0))
            .build(manager)
            .map_err(|error| CloudError::unavailable(format!("database pool failed: {error}")))?;
        Ok(Self::from_pool(pool))
    }

    pub(crate) fn connection(&self) -> Result<CloudPgConnection, CloudError> {
        self.pool
            .pool
            .as_ref()
            .ok_or_else(|| CloudError::unavailable("database pool has been dropped"))?
            .get()
            .map_err(|error| CloudError::unavailable(format!("database pool unavailable: {error}")))
    }

    /// Applies the idempotent IM Cloud core migration. Used by integration
    /// tests and local diagnostics; production rollouts run the database CLI.
    pub fn ensure_cloud_schema(&self) -> Result<(), CloudError> {
        let mut client = self.connection()?;
        client
            .batch_execute(include_str!(
                "../../../database/migrations/postgres/0013_im_cloud_core.up.sql"
            ))
            .map_err(CloudError::from)?;
        Ok(())
    }
}

/// Runs a blocking cloud operation on the blocking pool. Callers own every
/// captured value, so no lock guard or borrowed request crosses the await.
pub async fn spawn_cloud<T, F>(f: F) -> Result<T, CloudError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CloudError> + Send + 'static,
{
    match tokio::task::spawn_blocking(f).await {
        Ok(result) => result,
        Err(error) => {
            tracing::error!(target: "sdkwork.im.cloud", %error, "cloud storage worker failed");
            Err(CloudError::internal("cloud storage worker failed"))
        }
    }
}

fn verify_production_sslmode(database_url: &str) -> Result<(), CloudError> {
    let environment = std::env::var("SDKWORK_IM_ENVIRONMENT").unwrap_or_default();
    let environment = environment.trim().to_ascii_lowercase();
    let is_production = !matches!(
        environment.as_str(),
        "" | "dev" | "development" | "test" | "testing"
    );
    if !is_production {
        return Ok(());
    }
    let lowered = database_url.to_ascii_lowercase();
    let requires_tls = lowered.contains("sslmode=require")
        || lowered.contains("sslmode=verify-ca")
        || lowered.contains("sslmode=verify-full");
    if !requires_tls {
        return Err(CloudError::unavailable(
            "production database URL must require TLS (sslmode=require or sslmode=verify-full)",
        ));
    }
    Ok(())
}

pub(crate) fn validate_admin_scope(scope: &AdminScope) -> Result<(), CloudError> {
    if scope.tenant_id.trim().is_empty() {
        return Err(CloudError::forbidden(
            "a verified tenant scope is required for IM Cloud management",
        ));
    }
    if scope.organization_id.trim().is_empty() {
        return Err(CloudError::forbidden(
            "a verified organization scope is required for IM Cloud management",
        ));
    }
    Ok(())
}

pub(crate) fn validate_app_scope(scope: &AppScope) -> Result<(), CloudError> {
    if scope.tenant_id.trim().is_empty()
        || scope.organization_id.trim().is_empty()
        || scope.application_id.trim().is_empty()
    {
        return Err(CloudError::unauthorized(
            "the credential does not resolve to a complete application scope",
        ));
    }
    if !is_cloud_environment(scope.environment.as_str()) {
        return Err(CloudError::unauthorized(
            "the credential does not resolve to a supported application environment",
        ));
    }
    Ok(())
}

pub(crate) fn validate_user_scope(scope: &UserScope) -> Result<(), CloudError> {
    validate_app_scope(&scope.app)?;
    if scope.user_id.trim().is_empty() {
        return Err(CloudError::unauthorized(
            "the credential does not resolve to an application user",
        ));
    }
    Ok(())
}

pub(crate) fn new_id(prefix: &str, random_len: usize) -> String {
    format!("{prefix}_{}", sdkwork_utils_rust::random_string(random_len))
}

pub(crate) fn encode_cursor<T: serde::Serialize>(cursor: &T) -> Result<String, CloudError> {
    let bytes = serde_json::to_vec(cursor)
        .map_err(|error| CloudError::internal(format!("cursor encode failed: {error}")))?;
    Ok(base64url_encode(&bytes))
}

pub(crate) fn decode_id_cursor(
    raw: Option<&str>,
    field: &str,
) -> Result<Option<String>, CloudError> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let bytes = base64url_decode(raw)
        .ok_or_else(|| CloudError::bad_request(format!("invalid {field} cursor encoding")))?;
    let cursor: IdCursor = serde_json::from_slice(&bytes)
        .map_err(|_| CloudError::bad_request(format!("invalid {field} cursor payload")))?;
    if cursor.id.trim().is_empty() || cursor.id.len() > 512 {
        return Err(CloudError::bad_request(format!(
            "invalid {field} cursor identity"
        )));
    }
    Ok(Some(cursor.id))
}

pub(crate) fn decode_conversation_cursor(
    raw: Option<&str>,
) -> Result<Option<ConversationCursor>, CloudError> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let bytes = base64url_decode(raw)
        .ok_or_else(|| CloudError::bad_request("invalid conversation cursor encoding"))?;
    let cursor: ConversationCursor = serde_json::from_slice(&bytes)
        .map_err(|_| CloudError::bad_request("invalid conversation cursor payload"))?;
    if cursor.id.trim().is_empty() || cursor.id.len() > 128 {
        return Err(CloudError::bad_request(
            "invalid conversation cursor identity",
        ));
    }
    Ok(Some(cursor))
}

/// Converts a CloudError into the canonical HTTP status code for direct
/// diagnostics and route mapping.
pub fn http_status_for(kind: CloudErrorKind) -> u16 {
    match kind {
        CloudErrorKind::BadRequest => 400,
        CloudErrorKind::Unauthorized => 401,
        CloudErrorKind::Forbidden => 403,
        CloudErrorKind::NotFound => 404,
        CloudErrorKind::Conflict => 409,
        CloudErrorKind::Unavailable => 503,
        CloudErrorKind::Internal => 500,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_cursor_round_trips_encoded_payload() {
        let encoded = encode_cursor(&IdCursor {
            id: "resource-1".to_owned(),
        })
        .expect("cursor encode");
        let decoded = decode_id_cursor(Some(&encoded), "Test").expect("cursor decode");
        assert_eq!(decoded.as_deref(), Some("resource-1"));
    }

    #[test]
    fn id_cursor_rejects_raw_or_empty_identity_payloads() {
        assert!(decode_id_cursor(Some("raw-user-id"), "Test").is_err());
        let empty_id = base64url_encode(b"{\"id\":\"\"}");
        assert!(decode_id_cursor(Some(&empty_id), "Test").is_err());
        assert_eq!(
            decode_id_cursor(Some("   "), "Test").expect("blank cursor is absent"),
            None
        );
    }

    #[test]
    fn error_kinds_map_to_canonical_http_statuses() {
        assert_eq!(http_status_for(CloudErrorKind::BadRequest), 400);
        assert_eq!(http_status_for(CloudErrorKind::Unauthorized), 401);
        assert_eq!(http_status_for(CloudErrorKind::Forbidden), 403);
        assert_eq!(http_status_for(CloudErrorKind::NotFound), 404);
        assert_eq!(http_status_for(CloudErrorKind::Conflict), 409);
        assert_eq!(http_status_for(CloudErrorKind::Unavailable), 503);
        assert_eq!(http_status_for(CloudErrorKind::Internal), 500);
    }

    #[test]
    fn scope_validation_rejects_missing_scope_or_unknown_environment() {
        let missing_app = AppScope::new("t1", "0", "  ", "production");
        assert!(validate_app_scope(&missing_app).is_err());
        let agent_scope = AppScope::new("t1", "0", "app1", "production");
        assert!(validate_app_scope(&agent_scope).is_ok());
        let bad_env = AppScope::new("t1", "0", "app1", "staging");
        assert!(validate_app_scope(&bad_env).is_err());
        let bad_user = UserScope::new(agent_scope, " ");
        assert!(validate_user_scope(&bad_user).is_err());
        assert!(validate_admin_scope(&AdminScope::new("", "0")).is_err());
        assert!(validate_admin_scope(&AdminScope::new("t1", "")).is_err());
    }
}
