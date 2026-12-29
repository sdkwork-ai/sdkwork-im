//! PostgreSQL store for IM user profile extensions.

use std::sync::Arc;

use im_platform_contracts::ContractError;
use r2d2::Pool;

use crate::{
    SocialPostgresConnectionManager, optional_postgres_timestamptz, postgres_pool_client,
    postgres_timestamptz, postgres_unavailable, run_postgres_io,
};

/// User profile record for database storage.
#[derive(Clone, Debug)]
pub struct UserProfileRecord {
    pub tenant_id: String,
    pub organization_id: String,
    pub user_id: String,
    pub im_nickname: Option<String>,
    pub im_avatar_url: Option<String>,
    pub im_status_message: Option<String>,
    pub im_online_status: String,
    pub last_active_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Trait for user profile persistence.
pub trait UserProfileStore: Send + Sync {
    fn get_by_user_id(
        &self,
        tenant_id: &str,
        org_id: &str,
        user_id: &str,
    ) -> Result<Option<UserProfileRecord>, ContractError>;
    fn upsert_profile(&self, record: &UserProfileRecord) -> Result<(), ContractError>;
}

const GET_BY_USER_ID_SQL: &str = r#"
SELECT profile.tenant_id, profile.organization_id, profile.user_id,
       profile.im_nickname, profile.im_avatar_url, detail.im_status_message,
       profile.im_online_status, profile.last_active_at::text,
       profile.created_at::text, profile.updated_at::text
FROM im_user_profiles AS profile
INNER JOIN im_user_profiles_detail AS detail
  ON detail.tenant_id = profile.tenant_id
 AND detail.organization_id = profile.organization_id
 AND detail.user_id = profile.user_id
WHERE profile.tenant_id = $1 AND profile.organization_id = $2 AND profile.user_id = $3
"#;

const UPSERT_PROFILE_SQL: &str = r#"
WITH upserted AS (
    INSERT INTO im_user_profiles (
        tenant_id, organization_id, user_id, im_nickname, im_avatar_url, im_status_message,
        im_online_status, last_active_at, created_at, updated_at
    ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8::timestamptz, $9::timestamptz, $10::timestamptz)
    ON CONFLICT (tenant_id, organization_id, user_id) DO UPDATE SET
        im_nickname = COALESCE(EXCLUDED.im_nickname, im_user_profiles.im_nickname),
        im_avatar_url = COALESCE(EXCLUDED.im_avatar_url, im_user_profiles.im_avatar_url),
        im_status_message = COALESCE(EXCLUDED.im_status_message, im_user_profiles.im_status_message),
        updated_at = EXCLUDED.updated_at
    RETURNING tenant_id, organization_id, user_id, im_status_message,
        im_notification_prefs, im_mute_settings, im_privacy_settings, created_at, updated_at
)
INSERT INTO im_user_profiles_detail (
    tenant_id, organization_id, user_id, im_status_message,
    im_notification_prefs, im_mute_settings, im_privacy_settings, created_at, updated_at
)
SELECT tenant_id, organization_id, user_id, im_status_message,
    im_notification_prefs, im_mute_settings, im_privacy_settings, created_at, updated_at
FROM upserted
WHERE upserted.tenant_id = $1 AND upserted.organization_id = $2
ON CONFLICT (tenant_id, organization_id, user_id) DO UPDATE SET
    im_status_message = EXCLUDED.im_status_message,
    im_notification_prefs = EXCLUDED.im_notification_prefs,
    im_mute_settings = EXCLUDED.im_mute_settings,
    im_privacy_settings = EXCLUDED.im_privacy_settings,
    updated_at = EXCLUDED.updated_at
"#;

fn row_to_record(row: &postgres::Row) -> UserProfileRecord {
    UserProfileRecord {
        tenant_id: row.get("tenant_id"),
        organization_id: row.get("organization_id"),
        user_id: row.get("user_id"),
        im_nickname: row.get("im_nickname"),
        im_avatar_url: row.get("im_avatar_url"),
        im_status_message: row.get("im_status_message"),
        im_online_status: row.get("im_online_status"),
        last_active_at: row.get("last_active_at"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

/// PostgreSQL-backed user profile store.
#[derive(Clone)]
pub struct PostgresUserProfileStore {
    pool: Arc<Pool<SocialPostgresConnectionManager>>,
}

impl PostgresUserProfileStore {
    pub fn new(pool: Arc<Pool<SocialPostgresConnectionManager>>) -> Self {
        Self { pool }
    }
}

impl UserProfileStore for PostgresUserProfileStore {
    fn get_by_user_id(
        &self,
        tenant_id: &str,
        org_id: &str,
        user_id: &str,
    ) -> Result<Option<UserProfileRecord>, ContractError> {
        let pool = self.pool.clone();
        let tid = tenant_id.to_string();
        let oid = org_id.to_string();
        let uid = user_id.to_string();
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "get_user_profile")?;
            let row = client
                .query_opt(GET_BY_USER_ID_SQL, &[&tid, &oid, &uid])
                .map_err(|e| postgres_unavailable("get_user_profile", e))?;
            Ok(row.map(|r| row_to_record(&r)))
        })
    }

    fn upsert_profile(&self, record: &UserProfileRecord) -> Result<(), ContractError> {
        let pool = self.pool.clone();
        let r = record.clone();
        run_postgres_io(move || {
            let mut client = postgres_pool_client(&pool, "upsert_user_profile")?;
            let last_active_at =
                optional_postgres_timestamptz(r.last_active_at.as_deref(), "last_active_at")?;
            let created_at = postgres_timestamptz(r.created_at.as_str(), "created_at")?;
            let updated_at = postgres_timestamptz(r.updated_at.as_str(), "updated_at")?;
            client
                .execute(
                    UPSERT_PROFILE_SQL,
                    &[
                        &r.tenant_id,
                        &r.organization_id,
                        &r.user_id,
                        &r.im_nickname,
                        &r.im_avatar_url,
                        &r.im_status_message,
                        &r.im_online_status,
                        &last_active_at,
                        &created_at,
                        &updated_at,
                    ],
                )
                .map_err(|e| postgres_unavailable("upsert_user_profile", e))?;
            Ok(())
        })
    }
}
