//! Application end users, devices, sessions, and IM-issued user tokens.
//!
//! Application users are communication identities owned by the customer
//! application. They are not SDKWork IAM accounts and never authenticate
//! console operations.

use std::collections::HashMap;

use chrono::{Duration, Utc};
use serde_json::{Value, json};

use crate::application::{
    insert_audit, normalize_limit, normalize_name, normalize_object, normalize_optional_text,
};
use crate::db::{
    CloudService, decode_id_cursor, encode_cursor, new_id, validate_app_scope,
    validate_user_scope,
};
use crate::error::CloudError;
use crate::model::{
    AppScope, AppUserView, CreateUserRequest, CursorPage, DeviceView, IdCursor, IssueTokenRequest,
    PageInfo, TokenPayload, TokenView, UpdateUserRequest, UserScope, VerifiedUserSession,
};
use sdkwork_utils_rust::{
    base64url_decode, base64url_encode, hmac_sha256_base64url, secure_compare,
};

const USER_HOT_COLUMNS: &str = "user_id, nickname, avatar_url, gender, status, \
    platform_user_id, created_at, updated_at, last_active_at, deactivated_at";

const USER_JOINED_COLUMNS: &str = "user_row.user_id, user_row.nickname, user_row.avatar_url, \
    user_row.gender, detail.profile_json, detail.custom_fields_json, detail.tags_json, \
    user_row.status, user_row.platform_user_id, user_row.created_at, user_row.updated_at, \
    user_row.last_active_at, user_row.deactivated_at";

const DEVICE_COLUMNS: &str = "device_id, user_id, device_name, device_type, os_version, \
    client_version, status, created_at, last_active_at, revoked_at";

const MAX_TOKEN_LIFETIME_SECONDS: i64 = 90 * 24 * 60 * 60;
const DEFAULT_TOKEN_LIFETIME_SECONDS: i64 = 7 * 24 * 60 * 60;

impl CloudService {
    // -- users ------------------------------------------------------------

    pub fn create_user_sync(
        &self,
        app: &AppScope,
        request: &CreateUserRequest,
    ) -> Result<AppUserView, CloudError> {
        self.create_user_with_actor_sync(
            app,
            request,
            "application",
            app.application_id.as_str(),
        )
    }

    /// Creates an application user and records a scoped audit event with the
    /// caller-supplied actor identity.
    pub fn create_user_with_actor_sync(
        &self,
        app: &AppScope,
        request: &CreateUserRequest,
        actor_kind: &str,
        actor_id: &str,
    ) -> Result<AppUserView, CloudError> {
        validate_app_scope(app)?;
        let user_id = normalize_user_id(&request.user_id)?;
        let nickname = match request.nickname.as_deref() {
            Some(value) => normalize_name(value, 128, "nickname")?,
            None => String::new(),
        };
        let avatar_url = normalize_optional_text(request.avatar_url.as_deref(), 2048, "avatar URL")?;
        let gender = normalize_gender(request.gender.as_deref())?;
        let profile = normalize_object(request.profile.clone(), "user profile")?;
        let custom_fields = normalize_object(request.custom_fields.clone(), "custom fields")?;
        let tags = normalize_tags(request.tags.clone())?;
        let tags_json = serde_json::json!(tags);
        let platform_user_id =
            normalize_optional_text(request.platform_user_id.as_deref(), 128, "platform user id")?;

        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        tx.execute(
            "WITH inserted AS ( \
             INSERT INTO im_cloud_users \
             (tenant_id, organization_id, application_id, environment, user_id, nickname, \
              avatar_url, gender, profile_json, custom_fields_json, tags_json, platform_user_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
             RETURNING tenant_id, organization_id, application_id, environment, user_id, \
                profile_json, custom_fields_json, tags_json, created_at, updated_at) \
             INSERT INTO im_cloud_users_detail \
             (tenant_id, organization_id, application_id, environment, user_id, \
              profile_json, custom_fields_json, tags_json, created_at, updated_at) \
             SELECT tenant_id, organization_id, application_id, environment, user_id, \
                profile_json, custom_fields_json, tags_json, created_at, updated_at \
             FROM inserted WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &user_id,
                &nickname,
                &avatar_url,
                &gender,
                &profile,
                &custom_fields,
                &tags_json,
                &platform_user_id,
            ],
        )
        .map_err(|error| map_user_insert_error(error, &user_id))?;
        insert_audit(
            &mut tx,
            &app.admin(),
            &app.application_id,
            &app.environment,
            "user.created",
            actor_kind,
            actor_id,
            "user",
            &user_id,
        )?;
        tx.commit()?;
        self.get_user_sync(app, &user_id)
    }

    pub fn get_user_sync(
        &self,
        app: &AppScope,
        user_id: &str,
    ) -> Result<AppUserView, CloudError> {
        validate_app_scope(app)?;
        let user_id = normalize_user_id(user_id)?;
        let mut client = self.connection()?;
        let row = client
            .query_opt(
                &format!(
                    "SELECT {USER_JOINED_COLUMNS} \
                     FROM im_cloud_users AS user_row \
                     INNER JOIN im_cloud_users_detail AS detail \
                        ON detail.tenant_id = user_row.tenant_id \
                       AND detail.organization_id = user_row.organization_id \
                       AND detail.application_id = user_row.application_id \
                       AND detail.environment = user_row.environment \
                       AND detail.user_id = user_row.user_id \
                     WHERE user_row.tenant_id = $1 AND user_row.organization_id = $2 \
                       AND user_row.application_id = $3 AND user_row.environment = $4 \
                       AND user_row.user_id = $5"
                ),
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &user_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("application user not found"))?;
        Ok(user_from_row(&row))
    }

    pub fn list_users_sync(
        &self,
        app: &AppScope,
        limit: i64,
        cursor: Option<&str>,
        status: Option<&str>,
    ) -> Result<CursorPage<AppUserView>, CloudError> {
        validate_app_scope(app)?;
        let limit = normalize_limit(limit, 50, 200)?;
        let fetch_limit = limit + 1;
        let after = decode_id_cursor(cursor, "Users")?;
        let status = match status.map(str::trim).filter(|value| !value.is_empty()) {
            Some(value) => Some(normalize_status(value)?),
            None => None,
        };
        let mut client = self.connection()?;
        // Resolve the bounded hot-row page first; payload JSONB lives in the
        // detail table and is batch-hydrated only for the returned page ids.
        let rows = client.query(
            &format!(
                "SELECT {USER_HOT_COLUMNS} FROM im_cloud_users \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 \
                   AND ($5::text IS NULL OR status = $5) \
                   AND ($6::text IS NULL OR user_id > $6) \
                 ORDER BY user_id ASC LIMIT $7"
            ),
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &status,
                &after,
                &fetch_limit,
            ],
        )?;
        let has_more = rows.len() as i64 > limit;
        let page_rows: Vec<&postgres::Row> = rows.iter().take(limit as usize).collect();
        let page_ids: Vec<String> = page_rows
            .iter()
            .map(|row| row.get::<_, String>("user_id"))
            .collect();
        let mut details: HashMap<String, (Value, Value, Value)> = HashMap::new();
        if !page_ids.is_empty() {
            let detail_rows = client.query(
                "SELECT user_id, profile_json, custom_fields_json, tags_json \
                 FROM im_cloud_users_detail \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND user_id = ANY($5::text[])",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &page_ids,
                ],
            )?;
            for row in &detail_rows {
                details.insert(
                    row.get("user_id"),
                    (
                        row.get("profile_json"),
                        row.get("custom_fields_json"),
                        row.get("tags_json"),
                    ),
                );
            }
        }
        let items: Vec<AppUserView> = page_rows
            .iter()
            .map(|row| {
                let user_id: String = row.get("user_id");
                let (profile, custom_fields, tags_json) = details
                    .get(&user_id)
                    .cloned()
                    .unwrap_or_else(|| (json!({}), json!({}), json!([])));
                AppUserView {
                    user_id,
                    nickname: row.get("nickname"),
                    avatar_url: row.get("avatar_url"),
                    gender: row.get("gender"),
                    profile,
                    custom_fields,
                    tags: serde_json::from_value(tags_json).unwrap_or_default(),
                    status: row.get("status"),
                    platform_user_id: row.get("platform_user_id"),
                    created_at: row.get("created_at"),
                    updated_at: row.get("updated_at"),
                    last_active_at: row.get("last_active_at"),
                    deactivated_at: row.get("deactivated_at"),
                }
            })
            .collect();
        let next_cursor = if has_more {
            items
                .last()
                .map(|user| encode_cursor(&IdCursor { id: user.user_id.clone() }))
                .transpose()?
        } else {
            None
        };
        Ok(CursorPage {
            items,
            page_info: PageInfo::cursor(has_more, next_cursor),
        })
    }

    pub fn update_user_sync(
        &self,
        app: &AppScope,
        user_id: &str,
        request: &UpdateUserRequest,
    ) -> Result<AppUserView, CloudError> {
        self.update_user_with_actor_sync(
            app,
            user_id,
            request,
            "application",
            app.application_id.as_str(),
        )
    }

    /// Updates an application user profile/status and records a scoped audit
    /// event with the caller-supplied actor identity.
    pub fn update_user_with_actor_sync(
        &self,
        app: &AppScope,
        user_id: &str,
        request: &UpdateUserRequest,
        actor_kind: &str,
        actor_id: &str,
    ) -> Result<AppUserView, CloudError> {
        validate_app_scope(app)?;
        let user_id = normalize_user_id(user_id)?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let current_row = tx
            .query_opt(
                &format!(
                    "SELECT {USER_JOINED_COLUMNS} \
                     FROM im_cloud_users AS user_row \
                     INNER JOIN im_cloud_users_detail AS detail \
                        ON detail.tenant_id = user_row.tenant_id \
                       AND detail.organization_id = user_row.organization_id \
                       AND detail.application_id = user_row.application_id \
                       AND detail.environment = user_row.environment \
                       AND detail.user_id = user_row.user_id \
                     WHERE user_row.tenant_id = $1 AND user_row.organization_id = $2 \
                       AND user_row.application_id = $3 AND user_row.environment = $4 \
                       AND user_row.user_id = $5 \
                     FOR UPDATE OF user_row"
                ),
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &user_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("application user not found"))?;
        let current = user_from_row(&current_row);
        let nickname = match request.nickname.as_deref() {
            Some(value) => normalize_name(value, 128, "nickname")?,
            None => current.nickname.clone(),
        };
        let avatar_url = match &request.avatar_url {
            Some(value) => normalize_optional_text(Some(value.as_str()), 2048, "avatar URL")?,
            None => current.avatar_url.clone(),
        };
        let gender = match request.gender.as_deref() {
            Some(value) => normalize_gender(Some(value))?,
            None => current.gender.clone(),
        };
        let profile = match &request.profile {
            Some(value) => normalize_object(Some(value.clone()), "user profile")?,
            None => current.profile.clone(),
        };
        let custom_fields = match &request.custom_fields {
            Some(value) => normalize_object(Some(value.clone()), "custom fields")?,
            None => current.custom_fields.clone(),
        };
        let tags = match &request.tags {
            Some(value) => normalize_tags(Some(value.clone()))?,
            None => current
                .tags
                .clone(),
        };
        let status = match request.status.as_deref() {
            Some(value) => normalize_status(value)?,
            None => current.status.clone(),
        };
        let tags_json = serde_json::json!(tags);

        let changed = tx.execute(
            "WITH updated AS ( \
             UPDATE im_cloud_users \
             SET nickname = $6, avatar_url = $7, gender = $8, profile_json = $9, \
                 custom_fields_json = $10, tags_json = $11, status = $12, updated_at = NOW(), \
                 deactivated_at = CASE WHEN $12 = 'deactivated' \
                     THEN COALESCE(deactivated_at, NOW()) ELSE NULL END \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = $5 \
             RETURNING tenant_id, organization_id, application_id, environment, user_id, \
                profile_json, custom_fields_json, tags_json, created_at, updated_at) \
             INSERT INTO im_cloud_users_detail \
             (tenant_id, organization_id, application_id, environment, user_id, \
              profile_json, custom_fields_json, tags_json, created_at, updated_at) \
             SELECT tenant_id, organization_id, application_id, environment, user_id, \
                profile_json, custom_fields_json, tags_json, created_at, updated_at \
             FROM updated WHERE updated.tenant_id = $1 AND updated.organization_id = $2 \
             ON CONFLICT (tenant_id, organization_id, application_id, environment, user_id) \
             DO UPDATE SET profile_json = EXCLUDED.profile_json, \
                custom_fields_json = EXCLUDED.custom_fields_json, \
                tags_json = EXCLUDED.tags_json, updated_at = EXCLUDED.updated_at",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &user_id,
                &nickname,
                &avatar_url,
                &gender,
                &profile,
                &custom_fields,
                &tags_json,
                &status,
            ],
        )?;
        if changed == 0 {
            return Err(CloudError::not_found("application user not found"));
        }
        // Disabling/deactivating a user must revoke every active session in the
        // same transaction so re-enabling the profile can never resurrect a
        // previously issued device token.
        if status != "active" {
            tx.execute(
                "UPDATE im_cloud_user_sessions SET revoked_at = NOW() \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND user_id = $5 AND revoked_at IS NULL",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &user_id,
                ],
            )?;
        }
        // Profile/status changes are observable through the per-user sync log
        // so multi-device clients can refresh cached user identity without
        // requiring a full user-list rescan.
        crate::messaging::append_user_event(
            &mut tx,
            app,
            &user_id,
            "user.updated",
            None,
            None,
            &json!({"userId": user_id}),
        )?;
        insert_audit(
            &mut tx,
            &app.admin(),
            &app.application_id,
            &app.environment,
            "user.updated",
            actor_kind,
            actor_id,
            "user",
            &user_id,
        )?;
        tx.commit()?;
        self.get_user_sync(app, &user_id)
    }

    // -- tokens -----------------------------------------------------------

    pub fn issue_user_token_sync(
        &self,
        app: &AppScope,
        user_id: &str,
        request: &IssueTokenRequest,
    ) -> Result<TokenView, CloudError> {
        self.issue_user_token_with_actor_sync(
            app,
            user_id,
            request,
            "application",
            app.application_id.as_str(),
        )
    }

    /// Issues a device-bound application user token and records a scoped audit
    /// event with the caller-supplied actor identity.
    pub fn issue_user_token_with_actor_sync(
        &self,
        app: &AppScope,
        user_id: &str,
        request: &IssueTokenRequest,
        actor_kind: &str,
        actor_id: &str,
    ) -> Result<TokenView, CloudError> {
        validate_app_scope(app)?;
        let user_id = normalize_user_id(user_id)?;
        let mut client = self.connection()?;
        // One scoped lookup resolves the user status and application token
        // secret; the previous flow issued a full user/detail read plus a
        // separate secret query before any write.
        let account_row = client
            .query_opt(
                "SELECT user_row.status, app.token_secret, \
                        app.status AS app_status, environment_row.status AS env_status \
                 FROM im_cloud_users AS user_row \
                 LEFT JOIN im_cloud_applications AS app \
                   ON app.tenant_id = user_row.tenant_id \
                  AND app.organization_id = user_row.organization_id \
                  AND app.application_id = user_row.application_id \
                 LEFT JOIN im_cloud_application_environments AS environment_row \
                   ON environment_row.tenant_id = user_row.tenant_id \
                  AND environment_row.organization_id = user_row.organization_id \
                  AND environment_row.application_id = user_row.application_id \
                  AND environment_row.environment = user_row.environment \
                 WHERE user_row.tenant_id = $1 AND user_row.organization_id = $2 \
                   AND user_row.application_id = $3 AND user_row.environment = $4 \
                   AND user_row.user_id = $5",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &user_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("application user not found"))?;
        let status: String = account_row.get("status");
        if status != "active" {
            return Err(CloudError::forbidden("the application user is not active"));
        }
        let app_status: Option<String> = account_row.get("app_status");
        if app_status.as_deref() != Some("active") {
            return Err(CloudError::forbidden("the application is not active"));
        }
        let env_status: Option<String> = account_row.get("env_status");
        if env_status.as_deref() != Some("active") {
            return Err(CloudError::forbidden(
                "the application environment is not active",
            ));
        }
        let token_secret: String = account_row
            .get::<_, Option<String>>("token_secret")
            .ok_or_else(|| CloudError::internal("application token secret is unavailable"))?;
        let device_id = match request
            .device_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) => normalize_user_id(value)?,
            None => new_id("dev", 24),
        };
        let device_name = request.device_name.clone().unwrap_or_default();
        let device_type = request.device_type.clone().unwrap_or_else(|| "unknown".to_owned());
        let os_version = request.os_version.clone().unwrap_or_default();
        let client_version = request.client_version.clone().unwrap_or_default();
        for (value, field, max) in [
            (&device_name, "device name", 128usize),
            (&device_type, "device type", 64usize),
            (&os_version, "OS version", 64usize),
            (&client_version, "client version", 64usize),
        ] {
            if value.chars().count() > max || value.chars().any(char::is_control) {
                return Err(CloudError::bad_request(format!(
                    "{field} is too long or contains control characters"
                )));
            }
        }
        let lifetime = request
            .expires_in_seconds
            .unwrap_or(DEFAULT_TOKEN_LIFETIME_SECONDS)
            .clamp(60, MAX_TOKEN_LIFETIME_SECONDS);
        let expires_at = Utc::now() + Duration::seconds(lifetime);
        let session_id = new_id("imsess", 24);

        let payload = TokenPayload {
            v: 1,
            sid: session_id.clone(),
            uid: user_id.clone(),
            aid: app.application_id.clone(),
            tid: app.tenant_id.clone(),
            oid: app.organization_id.clone(),
            env: app.environment.clone(),
            exp: expires_at.timestamp(),
        };
        let token = mint_user_token(&payload, &token_secret)?;

        // Upsert the device, create the session, and touch the user in one
        // data-modifying CTE so token issuance stays a compact transaction.
        let mut tx = client.transaction()?;
        tx.query_one(
            "WITH device AS ( \
             INSERT INTO im_cloud_devices \
             (tenant_id, organization_id, application_id, environment, user_id, device_id, \
              device_name, device_type, os_version, client_version, status, last_active_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'active', NOW()) \
             ON CONFLICT (tenant_id, organization_id, application_id, environment, user_id, \
                          device_id) \
             DO UPDATE SET device_name = EXCLUDED.device_name, \
                 device_type = EXCLUDED.device_type, os_version = EXCLUDED.os_version, \
                 client_version = EXCLUDED.client_version, status = 'active', \
                 revoked_at = NULL, last_active_at = NOW() \
             RETURNING tenant_id), \
             session AS ( \
             INSERT INTO im_cloud_user_sessions \
             (tenant_id, organization_id, application_id, environment, session_id, user_id, \
              device_id, expires_at) \
             SELECT $1, $2, $3, $4, $11, $5, $6, $12 FROM device \
             RETURNING session_id), \
             touched_user AS ( \
             UPDATE im_cloud_users SET last_active_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = $5 \
             RETURNING user_id) \
             SELECT (SELECT session_id FROM session) AS session_id, \
                    (SELECT user_id FROM touched_user) AS user_id",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &user_id,
                &device_id,
                &device_name,
                &device_type,
                &os_version,
                &client_version,
                &session_id,
                &expires_at,
            ],
        )?;
        insert_audit(
            &mut tx,
            &app.admin(),
            &app.application_id,
            &app.environment,
            "user.token_issued",
            actor_kind,
            actor_id,
            "user",
            &user_id,
        )?;
        tx.commit()?;

        Ok(TokenView {
            user_id,
            session_id,
            device_id,
            token,
            expires_at,
        })
    }

    /// Verifies an IM-issued user token and its backing session, device, user,
    /// application, and environment rows. Any missing or disabled row fails
    /// closed.
    pub fn verify_user_token_sync(&self, raw_token: &str) -> Result<VerifiedUserSession, CloudError> {
        let invalid = || CloudError::unauthorized("invalid or expired application user token");
        let raw_token = raw_token.trim();
        let rest = raw_token.strip_prefix("imut.").ok_or_else(invalid)?;
        let (payload_b64, signature) = rest.split_once('.').ok_or_else(invalid)?;
        let payload_bytes = base64url_decode(payload_b64).ok_or_else(invalid)?;
        let payload: TokenPayload = serde_json::from_slice(&payload_bytes).map_err(|_| invalid())?;
        if payload.v != 1 {
            return Err(invalid());
        }
        if payload.exp <= Utc::now().timestamp() {
            return Err(CloudError::unauthorized("application user token has expired"));
        }
        if !crate::model::is_cloud_environment(payload.env.as_str()) {
            return Err(invalid());
        }
        let mut client = self.connection()?;
        // Resolve credential metadata and every revocation/status row in one
        // scoped round trip instead of five sequential queries on the hot
        // client-resolve path. Signature verification still runs before any
        // status decision, matching the previous failure semantics.
        let row = client
            .query_opt(
                "SELECT a.token_secret, \
                        a.status AS app_status, \
                        e.status AS env_status, \
                        s.user_id AS session_user_id, \
                        s.device_id AS session_device_id, \
                        s.expires_at AS session_expires_at, \
                        s.revoked_at AS session_revoked_at, \
                        u.status AS user_status, \
                        d.status AS device_status \
                 FROM im_cloud_applications AS a \
                 LEFT JOIN im_cloud_application_environments AS e \
                   ON e.tenant_id = a.tenant_id AND e.organization_id = a.organization_id \
                  AND e.application_id = a.application_id AND e.environment = $4 \
                 LEFT JOIN im_cloud_user_sessions AS s \
                   ON s.tenant_id = a.tenant_id AND s.organization_id = a.organization_id \
                  AND s.application_id = a.application_id AND s.environment = $4 \
                  AND s.session_id = $5 \
                 LEFT JOIN im_cloud_users AS u \
                   ON u.tenant_id = a.tenant_id AND u.organization_id = a.organization_id \
                  AND u.application_id = a.application_id AND u.environment = $4 \
                  AND u.user_id = $6 \
                 LEFT JOIN im_cloud_devices AS d \
                   ON d.tenant_id = a.tenant_id AND d.organization_id = a.organization_id \
                  AND d.application_id = a.application_id AND d.environment = $4 \
                  AND d.user_id = s.user_id AND d.device_id = s.device_id \
                 WHERE a.application_id = $1 AND a.tenant_id = $2 AND a.organization_id = $3",
                &[
                    &payload.aid,
                    &payload.tid,
                    &payload.oid,
                    &payload.env,
                    &payload.sid,
                    &payload.uid,
                ],
            )?
            .ok_or_else(invalid)?;
        let token_secret: String = row.get("token_secret");
        let expected = hmac_sha256_base64url(payload_b64.as_bytes(), token_secret.as_bytes());
        if !secure_compare(&expected, signature) {
            return Err(invalid());
        }
        let app_status: String = row.get("app_status");
        if app_status != "active" {
            return Err(CloudError::forbidden("the application is not active"));
        }
        let env_status: Option<String> = row.get("env_status");
        if env_status.as_deref() != Some("active") {
            return Err(CloudError::forbidden("the application environment is not active"));
        }
        let session_user_id: Option<String> = row.get("session_user_id");
        let device_id: Option<String> = row.get("session_device_id");
        let session_expires: Option<chrono::DateTime<Utc>> = row.get("session_expires_at");
        let revoked_at: Option<chrono::DateTime<Utc>> = row.get("session_revoked_at");
        let (Some(session_user_id), Some(device_id), Some(session_expires)) =
            (session_user_id, device_id, session_expires)
        else {
            return Err(invalid());
        };
        if session_user_id != payload.uid || revoked_at.is_some() || session_expires <= Utc::now() {
            return Err(invalid());
        }
        let user_status: Option<String> = row.get("user_status");
        if user_status.as_deref() != Some("active") {
            return Err(CloudError::forbidden("the application user is not active"));
        }
        let device_status: Option<String> = row.get("device_status");
        if device_status.as_deref() != Some("active") {
            return Err(CloudError::forbidden("the device session has been revoked"));
        }
        Ok(VerifiedUserSession {
            scope: UserScope {
                app: AppScope {
                    tenant_id: payload.tid,
                    organization_id: payload.oid,
                    application_id: payload.aid,
                    environment: payload.env,
                },
                user_id: payload.uid,
            },
            session_id: payload.sid,
            device_id,
        })
    }

    // -- devices and sessions --------------------------------------------

    pub fn list_devices_sync(&self, user: &UserScope) -> Result<Vec<DeviceView>, CloudError> {
        validate_user_scope(user)?;
        let mut client = self.connection()?;
        let rows = client.query(
            &format!(
                "SELECT {DEVICE_COLUMNS} FROM im_cloud_devices \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND user_id = $5 \
                 ORDER BY last_active_at DESC, device_id ASC"
            ),
            &[
                &user.app.tenant_id,
                &user.app.organization_id,
                &user.app.application_id,
                &user.app.environment,
                &user.user_id,
            ],
        )?;
        Ok(rows.iter().map(device_from_row).collect())
    }

    pub fn revoke_device_sync(&self, user: &UserScope, device_id: &str) -> Result<(), CloudError> {
        self.revoke_device_with_actor_sync(user, device_id, "user", user.user_id.as_str())
    }

    /// Revokes a device and its sessions, recording the actor on the audit log.
    pub fn revoke_device_with_actor_sync(
        &self,
        user: &UserScope,
        device_id: &str,
        actor_kind: &str,
        actor_id: &str,
    ) -> Result<(), CloudError> {
        validate_user_scope(user)?;
        let device_id = normalize_user_id(device_id)?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let updated = tx.execute(
            "UPDATE im_cloud_devices \
             SET status = 'revoked', revoked_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = $5 AND device_id = $6 AND status = 'active'",
            &[
                &user.app.tenant_id,
                &user.app.organization_id,
                &user.app.application_id,
                &user.app.environment,
                &user.user_id,
                &device_id,
            ],
        )?;
        if updated == 0 {
            return Err(CloudError::not_found("device not found"));
        }
        tx.execute(
            "UPDATE im_cloud_user_sessions SET revoked_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = $5 AND device_id = $6 AND revoked_at IS NULL",
            &[
                &user.app.tenant_id,
                &user.app.organization_id,
                &user.app.application_id,
                &user.app.environment,
                &user.user_id,
                &device_id,
            ],
        )?;
        insert_audit(
            &mut tx,
            &user.app.admin(),
            &user.app.application_id,
            &user.app.environment,
            "device.revoked",
            actor_kind,
            actor_id,
            "device",
            &device_id,
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn revoke_session_sync(
        &self,
        user: &UserScope,
        session_id: &str,
    ) -> Result<(), CloudError> {
        self.revoke_session_with_actor_sync(user, session_id, "user", user.user_id.as_str())
    }

    /// Revokes a user session, recording the actor on the audit log.
    pub fn revoke_session_with_actor_sync(
        &self,
        user: &UserScope,
        session_id: &str,
        actor_kind: &str,
        actor_id: &str,
    ) -> Result<(), CloudError> {
        validate_user_scope(user)?;
        let session_id = normalize_user_id(session_id)?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let updated = tx.execute(
            "UPDATE im_cloud_user_sessions SET revoked_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = $5 AND session_id = $6 AND revoked_at IS NULL",
            &[
                &user.app.tenant_id,
                &user.app.organization_id,
                &user.app.application_id,
                &user.app.environment,
                &user.user_id,
                &session_id,
            ],
        )?;
        if updated == 0 {
            return Err(CloudError::not_found("session not found"));
        }
        insert_audit(
            &mut tx,
            &user.app.admin(),
            &user.app.application_id,
            &user.app.environment,
            "session.revoked",
            actor_kind,
            actor_id,
            "session",
            &session_id,
        )?;
        tx.commit()?;
        Ok(())
    }
}

fn mint_user_token(payload: &TokenPayload, secret: &str) -> Result<String, CloudError> {
    let bytes = serde_json::to_vec(payload)
        .map_err(|error| CloudError::internal(format!("token payload encode failed: {error}")))?;
    let payload_b64 = base64url_encode(&bytes);
    let signature = hmac_sha256_base64url(payload_b64.as_bytes(), secret.as_bytes());
    Ok(format!("imut.{payload_b64}.{signature}"))
}

fn normalize_user_id(value: &str) -> Result<String, CloudError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 128 {
        return Err(CloudError::bad_request(
            "user id must be 1 to 128 characters",
        ));
    }
    if value
        .chars()
        .any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(CloudError::bad_request(
            "user id must not contain whitespace or control characters",
        ));
    }
    Ok(value.to_owned())
}

fn normalize_gender(value: Option<&str>) -> Result<String, CloudError> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok("unknown".to_owned()),
        Some(value) if matches!(value, "male" | "female" | "unknown") => Ok(value.to_owned()),
        Some(_) => Err(CloudError::bad_request(
            "gender must be male, female, or unknown",
        )),
    }
}

fn normalize_tags(tags: Option<Vec<String>>) -> Result<Vec<String>, CloudError> {
    let Some(tags) = tags else {
        return Ok(Vec::new());
    };
    if tags.len() > 32 {
        return Err(CloudError::bad_request("at most 32 user tags are allowed"));
    }
    let mut normalized = Vec::with_capacity(tags.len());
    for tag in tags {
        let tag = tag.trim();
        if tag.is_empty() || tag.chars().count() > 64 || tag.chars().any(char::is_control) {
            return Err(CloudError::bad_request(
                "each user tag must be 1 to 64 characters without control characters",
            ));
        }
        normalized.push(tag.to_owned());
    }
    normalized.sort();
    normalized.dedup();
    Ok(normalized)
}

fn normalize_status(value: &str) -> Result<String, CloudError> {
    match value.trim() {
        "active" | "disabled" | "deactivated" => Ok(value.trim().to_owned()),
        _ => Err(CloudError::bad_request(
            "user status must be active, disabled, or deactivated",
        )),
    }
}

fn map_user_insert_error(error: postgres::Error, user_id: &str) -> CloudError {
    if let Some(db_error) = error.as_db_error()
        && db_error.code().code() == "23505"
    {
        return CloudError::conflict(format!("application user {user_id} already exists"));
    }
    CloudError::from(error)
}

fn user_from_row(row: &postgres::Row) -> AppUserView {
    let tags_json: Value = row.get("tags_json");
    AppUserView {
        user_id: row.get("user_id"),
        nickname: row.get("nickname"),
        avatar_url: row.get("avatar_url"),
        gender: row.get("gender"),
        profile: row.get("profile_json"),
        custom_fields: row.get("custom_fields_json"),
        tags: serde_json::from_value(tags_json).unwrap_or_default(),
        status: row.get("status"),
        platform_user_id: row.get("platform_user_id"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        last_active_at: row.get("last_active_at"),
        deactivated_at: row.get("deactivated_at"),
    }
}

fn device_from_row(row: &postgres::Row) -> DeviceView {
    DeviceView {
        device_id: row.get("device_id"),
        user_id: row.get("user_id"),
        device_name: row.get("device_name"),
        device_type: row.get("device_type"),
        os_version: row.get("os_version"),
        client_version: row.get("client_version"),
        status: row.get("status"),
        created_at: row.get("created_at"),
        last_active_at: row.get("last_active_at"),
        revoked_at: row.get("revoked_at"),
    }
}
