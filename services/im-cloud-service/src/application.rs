//! Application registry, environments, and application credentials.

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use postgres::GenericClient;
use serde_json::Value;

use crate::db::{
    CloudService, decode_id_cursor, encode_cursor, new_id, validate_admin_scope,
};
use crate::error::CloudError;
use crate::model::{
    AdminScope, ApplicationView, CLOUD_ENVIRONMENTS, CreateApplicationRequest,
    CreateCredentialRequest, CredentialSecretView, CredentialView, CursorPage, EnvironmentView,
    IdCursor, PageInfo, UpdateApplicationRequest,
};
use sdkwork_utils_rust::{
    base64url_decode, base64url_encode, random_string, secure_compare, sha256_hash,
};

const APPLICATION_COLUMNS: &str = "application_id, app_key, name, description, icon_url, \
    app_type, status, created_by, created_at, updated_at, disabled_at";

const ENVIRONMENT_COLUMNS: &str =
    "environment_row.environment, environment_row.status, detail.settings_json, \
     environment_row.created_at, environment_row.updated_at";

const ENVIRONMENT_DETAIL_JOIN: &str = "INNER JOIN im_cloud_application_environments_detail AS detail \
    ON detail.tenant_id = environment_row.tenant_id \
   AND detail.organization_id = environment_row.organization_id \
   AND detail.application_id = environment_row.application_id \
   AND detail.environment = environment_row.environment";

const CREDENTIAL_COLUMNS: &str = "credential.credential_id, credential.application_id, \
    credential.environment, credential.kind, credential.name, credential.secret_prefix, \
    detail.scopes_json, credential.status, credential.created_by, credential.created_at, \
    credential.last_used_at, credential.expires_at, credential.revoked_at";

const CREDENTIAL_DETAIL_JOIN: &str = "INNER JOIN im_cloud_credentials_detail AS detail \
    ON detail.tenant_id = credential.tenant_id \
   AND detail.organization_id = credential.organization_id \
   AND detail.application_id = credential.application_id \
   AND detail.environment = credential.environment \
   AND detail.credential_id = credential.credential_id";

impl CloudService {
    // -- applications -----------------------------------------------------

    pub fn create_application_sync(
        &self,
        admin: &AdminScope,
        request: &CreateApplicationRequest,
        created_by: &str,
    ) -> Result<ApplicationView, CloudError> {
        validate_admin_scope(admin)?;
        let app_key = normalize_app_key(&request.app_key)?;
        let name = normalize_name(&request.name, 120, "application name")?;
        let description = request.description.clone().unwrap_or_default();
        let icon_url = normalize_optional_text(request.icon_url.as_deref(), 2048, "icon URL")?;
        let app_type = request
            .app_type
            .as_deref()
            .map(|value| normalize_token(value, 64, "application type"))
            .transpose()?
            .unwrap_or_else(|| "general".to_owned());
        let settings = normalize_object(request.settings.clone(), "application settings")?;

        let application_id = new_id("imapp", 24);
        let token_secret = format!("{}{}", random_string(24), random_string(24));
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        tx.execute(
            "WITH inserted AS ( \
             INSERT INTO im_cloud_applications \
             (tenant_id, organization_id, application_id, app_key, name, description, icon_url, \
              app_type, settings_json, created_by, token_secret) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) \
             RETURNING tenant_id, organization_id, application_id, settings_json, \
                created_at, updated_at) \
             INSERT INTO im_cloud_applications_detail \
             (tenant_id, organization_id, application_id, settings_json, created_at, updated_at) \
             SELECT tenant_id, organization_id, application_id, settings_json, \
                created_at, updated_at FROM inserted \
             WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
            &[
                &admin.tenant_id,
                &admin.organization_id,
                &application_id,
                &app_key,
                &name,
                &description,
                &icon_url,
                &app_type,
                &settings,
                &created_by,
                &token_secret,
            ],
        )?;
        for environment in CLOUD_ENVIRONMENTS {
            tx.execute(
                "WITH inserted AS ( \
                 INSERT INTO im_cloud_application_environments \
                 (tenant_id, organization_id, application_id, environment) \
                 VALUES ($1, $2, $3, $4) \
                 RETURNING tenant_id, organization_id, application_id, environment, \
                    settings_json, created_at, updated_at) \
                 INSERT INTO im_cloud_application_environments_detail \
                 (tenant_id, organization_id, application_id, environment, settings_json, \
                  created_at, updated_at) \
                 SELECT tenant_id, organization_id, application_id, environment, \
                    settings_json, created_at, updated_at FROM inserted \
                 WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
                &[
                    &admin.tenant_id,
                    &admin.organization_id,
                    &application_id,
                    &environment,
                ],
            )?;
        }
        insert_audit(
            &mut tx,
            admin,
            &application_id,
            "",
            "application.created",
            "iam-user",
            created_by,
            "application",
            &application_id,
        )?;
        tx.commit()?;
        self.get_application_sync(admin, &application_id)
    }

    pub fn list_applications_sync(
        &self,
        admin: &AdminScope,
        limit: i64,
        cursor: Option<&str>,
    ) -> Result<CursorPage<ApplicationView>, CloudError> {
        validate_admin_scope(admin)?;
        let limit = normalize_limit(limit, 50, 200)?;
        let after = decode_id_cursor(cursor, "Applications")?;
        let fetch_limit = limit + 1;
        let mut client = self.connection()?;
        let rows = match after {
            Some(after) => client.query(
                &format!(
                    "SELECT {APPLICATION_COLUMNS} FROM im_cloud_applications \
                     WHERE tenant_id = $1 AND organization_id = $2 AND application_id > $3 \
                     ORDER BY application_id ASC LIMIT $4"
                ),
                &[
                    &admin.tenant_id,
                    &admin.organization_id,
                    &after,
                    &fetch_limit,
                ],
            )?,
            None => client.query(
                &format!(
                    "SELECT {APPLICATION_COLUMNS} FROM im_cloud_applications \
                     WHERE tenant_id = $1 AND organization_id = $2 \
                     ORDER BY application_id ASC LIMIT $3"
                ),
                &[&admin.tenant_id, &admin.organization_id, &fetch_limit],
            )?,
        };
        let has_more = rows.len() as i64 > limit;
        let page_rows: Vec<&postgres::Row> = rows.iter().take(limit as usize).collect();
        // Batch-load environments for the whole application page in one query
        // so list latency does not grow with page size (was one query per app).
        let application_ids: Vec<String> = page_rows
            .iter()
            .map(|row| row.get("application_id"))
            .collect();
        let environments_by_application: HashMap<String, Vec<EnvironmentView>> =
            if application_ids.is_empty() {
                HashMap::new()
            } else {
                let environment_rows = client.query(
                    &format!(
                        "SELECT environment_row.application_id, {ENVIRONMENT_COLUMNS} \
                         FROM im_cloud_application_environments AS environment_row \
                         {ENVIRONMENT_DETAIL_JOIN} \
                         WHERE environment_row.tenant_id = $1 \
                           AND environment_row.organization_id = $2 \
                           AND environment_row.application_id = ANY($3::text[]) \
                         ORDER BY environment_row.application_id ASC, CASE environment_row.environment \
                           WHEN 'development' THEN 1 WHEN 'test' THEN 2 ELSE 3 END"
                    ),
                    &[&admin.tenant_id, &admin.organization_id, &application_ids],
                )?;
                let mut grouped: HashMap<String, Vec<EnvironmentView>> = HashMap::new();
                for row in &environment_rows {
                    let application_id: String = row.get("application_id");
                    grouped
                        .entry(application_id)
                        .or_default()
                        .push(environment_from_row(row));
                }
                grouped
            };
        let mut applications = Vec::with_capacity(page_rows.len());
        for row in page_rows {
            let mut view = application_from_row(row);
            view.environments = environments_by_application
                .get(&view.application_id)
                .cloned()
                .unwrap_or_default();
            applications.push(view);
        }
        let next_cursor = if has_more {
            applications
                .last()
                .map(|app| encode_cursor(&IdCursor { id: app.application_id.clone() }))
                .transpose()?
        } else {
            None
        };
        Ok(CursorPage {
            items: applications,
            page_info: PageInfo::cursor(has_more, next_cursor),
        })
    }

    pub fn get_application_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
    ) -> Result<ApplicationView, CloudError> {
        validate_admin_scope(admin)?;
        let mut client = self.connection()?;
        let row = client
            .query_opt(
                &format!(
                    "SELECT {APPLICATION_COLUMNS} FROM im_cloud_applications \
                     WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3"
                ),
                &[&admin.tenant_id, &admin.organization_id, &application_id],
            )?
            .ok_or_else(|| CloudError::not_found("application not found"))?;
        let mut view = application_from_row(&row);
        view.environments = load_environments(&mut *client, admin, application_id)?;
        Ok(view)
    }

    pub fn update_application_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
        request: &UpdateApplicationRequest,
        actor_id: &str,
    ) -> Result<ApplicationView, CloudError> {
        validate_admin_scope(admin)?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let current_row = tx
            .query_opt(
                "SELECT application.name, application.description, application.icon_url, \
                        application.app_type, application.status, detail.settings_json \
                 FROM im_cloud_applications AS application \
                 INNER JOIN im_cloud_applications_detail AS detail \
                    ON detail.tenant_id = application.tenant_id \
                   AND detail.organization_id = application.organization_id \
                   AND detail.application_id = application.application_id \
                 WHERE application.tenant_id = $1 AND application.organization_id = $2 \
                   AND application.application_id = $3 \
                 FOR UPDATE OF application",
                &[&admin.tenant_id, &admin.organization_id, &application_id],
            )?
            .ok_or_else(|| CloudError::not_found("application not found"))?;
        let current_name: String = current_row.get("name");
        let current_description: String = current_row.get("description");
        let current_icon_url: Option<String> = current_row.get("icon_url");
        let current_app_type: String = current_row.get("app_type");
        let current_status: String = current_row.get("status");
        let current_settings: Value = current_row.get("settings_json");
        let name = match request.name.as_deref() {
            Some(value) => normalize_name(value, 120, "application name")?,
            None => current_name,
        };
        let description = request
            .description
            .clone()
            .unwrap_or(current_description);
        let icon_url = match &request.icon_url {
            Some(value) => normalize_optional_text(Some(value.as_str()), 2048, "icon URL")?,
            None => current_icon_url,
        };
        let app_type = match request.app_type.as_deref() {
            Some(value) => normalize_token(value, 64, "application type")?,
            None => current_app_type,
        };
        let status = match request.status.as_deref() {
            Some(value) => match value {
                "active" | "disabled" => value.to_owned(),
                _ => {
                    return Err(CloudError::bad_request(
                        "application status must be active or disabled",
                    ));
                }
            },
            None => current_status,
        };
        let settings = match &request.settings {
            Some(value) => normalize_object(Some(value.clone()), "application settings")?,
            None => current_settings,
        };

        let changed = tx.execute(
            "WITH updated AS ( \
             UPDATE im_cloud_applications \
             SET name = $4, description = $5, icon_url = $6, app_type = $7, status = $8, \
                 settings_json = $9, updated_at = NOW(), \
                 disabled_at = CASE WHEN $8 = 'disabled' THEN COALESCE(disabled_at, NOW()) ELSE NULL END \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
             RETURNING tenant_id, organization_id, application_id, settings_json, \
                created_at, updated_at) \
             INSERT INTO im_cloud_applications_detail \
             (tenant_id, organization_id, application_id, settings_json, created_at, updated_at) \
             SELECT tenant_id, organization_id, application_id, settings_json, \
                created_at, updated_at FROM updated \
             WHERE updated.tenant_id = $1 AND updated.organization_id = $2 \
             ON CONFLICT (tenant_id, organization_id, application_id) DO UPDATE SET \
                settings_json = EXCLUDED.settings_json, \
                updated_at = EXCLUDED.updated_at",
            &[
                &admin.tenant_id,
                &admin.organization_id,
                &application_id,
                &name,
                &description,
                &icon_url,
                &app_type,
                &status,
                &settings,
            ],
        )?;
        if changed == 0 {
            return Err(CloudError::not_found("application not found"));
        }
        insert_audit(
            &mut tx,
            admin,
            application_id,
            "",
            "application.updated",
            "iam-user",
            actor_id,
            "application",
            application_id,
        )?;
        tx.commit()?;
        self.get_application_sync(admin, application_id)
    }

    pub fn list_environments_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
    ) -> Result<Vec<EnvironmentView>, CloudError> {
        validate_admin_scope(admin)?;
        self.get_application_sync(admin, application_id)?;
        let mut client = self.connection()?;
        load_environments(&mut *client, admin, application_id)
    }

    // -- credentials ------------------------------------------------------

    pub fn create_credential_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
        environment: &str,
        request: &CreateCredentialRequest,
        created_by: &str,
    ) -> Result<CredentialSecretView, CloudError> {
        validate_admin_scope(admin)?;
        let environment = normalize_environment(environment)?;
        let app = self.get_application_sync(admin, application_id)?;
        if app.status != "active" {
            return Err(CloudError::conflict(
                "cannot create credentials for a disabled application",
            ));
        }
        let kind = match request.kind.as_str() {
            "client" | "server" => request.kind.as_str(),
            _ => {
                return Err(CloudError::bad_request(
                    "credential kind must be client or server",
                ));
            }
        };
        let name = request
            .name
            .as_deref()
            .map(|value| normalize_name(value, 120, "credential name"))
            .transpose()?
            .unwrap_or_else(|| match kind {
                "server" => "server key".to_owned(),
                _ => "client credential".to_owned(),
            });
        let scopes = match &request.scopes {
            Some(values) if !values.is_empty() => values.clone(),
            _ => match kind {
                "server" => vec!["im.server".to_owned()],
                _ => vec!["im.client".to_owned()],
            },
        };
        if scopes.len() > 64 {
            return Err(CloudError::bad_request(
                "at most 64 credential scopes are allowed",
            ));
        }
        for scope in &scopes {
            normalize_token(scope, 64, "credential scope")?;
        }
        if let Some(expires_at) = request.expires_at
            && expires_at <= Utc::now()
        {
            return Err(CloudError::bad_request(
                "credential expiry must be in the future",
            ));
        }

        let prefix_marker = match kind {
            "server" => "imsk",
            _ => "imck",
        };
        // The lookup prefix carries the resolved tenant/organization scope
        // (base64url, '~'-separated) so credential resolution can bind both
        // scope columns instead of scanning across organizations.
        let tenant_segment = base64url_encode(admin.tenant_id.as_bytes());
        let organization_segment = base64url_encode(admin.organization_id.as_bytes());
        let secret_prefix = format!(
            "{prefix_marker}_{tenant_segment}~{organization_segment}~{}",
            random_string(12)
        );
        let raw_secret = format!("{secret_prefix}.{}", random_string(40));
        let secret_hash = sha256_hash(raw_secret.as_bytes());
        let credential_id = new_id("imcred", 24);
        let scopes_json = serde_json::to_value(&scopes)
            .map_err(|error| CloudError::internal(format!("scope encode failed: {error}")))?;

        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let env_row = tx
            .query_opt(
                "SELECT status FROM im_cloud_application_environments \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4",
                &[
                    &admin.tenant_id,
                    &admin.organization_id,
                    &application_id,
                    &environment,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("application environment not found"))?;
        let env_status: String = env_row.get(0);
        if env_status != "active" {
            return Err(CloudError::conflict(
                "cannot create credentials for a disabled environment",
            ));
        }
        insert_credential_row(
            &mut tx,
            admin,
            application_id,
            &environment,
            &credential_id,
            kind,
            &name,
            &secret_prefix,
            &secret_hash,
            &scopes_json,
            created_by,
            request.expires_at,
        )?;
        insert_audit(
            &mut tx,
            admin,
            application_id,
            &environment,
            "credential.created",
            "iam-user",
            created_by,
            "credential",
            &credential_id,
        )?;
        tx.commit()?;

        let credential = self.get_credential_sync(admin, application_id, &environment, &credential_id)?;
        Ok(CredentialSecretView {
            credential,
            secret: raw_secret,
        })
    }

    pub fn list_credentials_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
        environment: &str,
    ) -> Result<Vec<CredentialView>, CloudError> {
        validate_admin_scope(admin)?;
        let environment = normalize_environment(environment)?;
        self.get_application_sync(admin, application_id)?;
        let mut client = self.connection()?;
        let rows = client.query(
            &format!(
                "SELECT {CREDENTIAL_COLUMNS} FROM im_cloud_credentials AS credential \
                 {CREDENTIAL_DETAIL_JOIN} \
                 WHERE credential.tenant_id = $1 AND credential.organization_id = $2 \
                   AND credential.application_id = $3 AND credential.environment = $4 \
                 ORDER BY credential.created_at DESC, credential.credential_id DESC"
            ),
            &[
                &admin.tenant_id,
                &admin.organization_id,
                &application_id,
                &environment,
            ],
        )?;
        Ok(rows.iter().map(credential_from_row).collect())
    }

    pub fn get_credential_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
        environment: &str,
        credential_id: &str,
    ) -> Result<CredentialView, CloudError> {
        validate_admin_scope(admin)?;
        let environment = normalize_environment(environment)?;
        let mut client = self.connection()?;
        let row = client
            .query_opt(
                "SELECT credential.credential_id, credential.application_id, \
                        credential.environment, credential.kind, credential.name, \
                        credential.secret_prefix, detail.scopes_json, credential.status, \
                        credential.created_by, credential.created_at, credential.last_used_at, \
                        credential.expires_at, credential.revoked_at \
                 FROM im_cloud_credentials AS credential \
                 INNER JOIN im_cloud_credentials_detail AS detail \
                    ON detail.tenant_id = credential.tenant_id \
                   AND detail.organization_id = credential.organization_id \
                   AND detail.application_id = credential.application_id \
                   AND detail.environment = credential.environment \
                   AND detail.credential_id = credential.credential_id \
                 WHERE credential.tenant_id = $1 AND credential.organization_id = $2 \
                   AND credential.application_id = $3 AND credential.environment = $4 \
                   AND credential.credential_id = $5",
                &[
                    &admin.tenant_id,
                    &admin.organization_id,
                    &application_id,
                    &environment,
                    &credential_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("credential not found"))?;
        Ok(credential_from_row(&row))
    }

    pub fn revoke_credential_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
        environment: &str,
        credential_id: &str,
        actor_id: &str,
    ) -> Result<CredentialView, CloudError> {
        validate_admin_scope(admin)?;
        let environment = normalize_environment(environment)?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let updated = tx.execute(
            "UPDATE im_cloud_credentials \
             SET status = 'revoked', revoked_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND credential_id = $5 AND status = 'active'",
            &[
                &admin.tenant_id,
                &admin.organization_id,
                &application_id,
                &environment,
                &credential_id,
            ],
        )?;
        if updated > 0 {
            insert_audit(
                &mut tx,
                admin,
                application_id,
                &environment,
                "credential.revoked",
                "iam-user",
                actor_id,
                "credential",
                credential_id,
            )?;
        }
        tx.commit()?;
        self.get_credential_sync(admin, application_id, &environment, credential_id)
    }

    pub fn rotate_credential_sync(
        &self,
        admin: &AdminScope,
        application_id: &str,
        environment: &str,
        credential_id: &str,
        created_by: &str,
    ) -> Result<CredentialSecretView, CloudError> {
        validate_admin_scope(admin)?;
        let environment = normalize_environment(environment)?;
        // Rotation creates the replacement and revokes the old credential in
        // one transaction while holding a row lock on the old credential.
        // Previously the two steps ran in separate transactions, so a failed or
        // racing revoke could leave two active secrets (or return an error
        // after the new secret was already persisted).
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let current_row = tx
            .query_opt(
                "SELECT credential.kind, credential.name, detail.scopes_json, \
                        credential.status, application.status AS app_status, \
                        environment_row.status AS env_status \
                 FROM im_cloud_credentials AS credential \
                 INNER JOIN im_cloud_credentials_detail AS detail \
                    ON detail.tenant_id = credential.tenant_id \
                   AND detail.organization_id = credential.organization_id \
                   AND detail.application_id = credential.application_id \
                   AND detail.environment = credential.environment \
                   AND detail.credential_id = credential.credential_id \
                 INNER JOIN im_cloud_applications AS application \
                    ON application.tenant_id = credential.tenant_id \
                   AND application.organization_id = credential.organization_id \
                   AND application.application_id = credential.application_id \
                 INNER JOIN im_cloud_application_environments AS environment_row \
                    ON environment_row.tenant_id = credential.tenant_id \
                   AND environment_row.organization_id = credential.organization_id \
                   AND environment_row.application_id = credential.application_id \
                   AND environment_row.environment = credential.environment \
                 WHERE credential.tenant_id = $1 AND credential.organization_id = $2 \
                   AND credential.application_id = $3 AND credential.environment = $4 \
                   AND credential.credential_id = $5 \
                 FOR UPDATE OF credential",
                &[
                    &admin.tenant_id,
                    &admin.organization_id,
                    &application_id,
                    &environment,
                    &credential_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("credential not found"))?;
        let current_status: String = current_row.get("status");
        if current_status != "active" {
            return Err(CloudError::conflict(
                "only an active credential can be rotated",
            ));
        }
        let app_status: String = current_row.get("app_status");
        if app_status != "active" {
            return Err(CloudError::conflict(
                "cannot create credentials for a disabled application",
            ));
        }
        let env_status: String = current_row.get("env_status");
        if env_status != "active" {
            return Err(CloudError::conflict(
                "cannot create credentials for a disabled environment",
            ));
        }
        let kind: String = current_row.get("kind");
        let name: String = current_row.get("name");
        let scopes_json: Value = current_row.get("scopes_json");
        let scopes: Vec<String> = serde_json::from_value(scopes_json)
            .map_err(|error| CloudError::internal(format!("scope decode failed: {error}")))?;
        let kind = match kind.as_str() {
            "client" | "server" => kind.as_str(),
            _ => {
                return Err(CloudError::internal(
                    "stored credential kind is not supported",
                ));
            }
        };
        let prefix_marker = match kind {
            "server" => "imsk",
            _ => "imck",
        };
        let tenant_segment = base64url_encode(admin.tenant_id.as_bytes());
        let organization_segment = base64url_encode(admin.organization_id.as_bytes());
        let new_secret_prefix = format!(
            "{prefix_marker}_{tenant_segment}~{organization_segment}~{}",
            random_string(12)
        );
        let raw_secret = format!("{new_secret_prefix}.{}", random_string(40));
        let secret_hash = sha256_hash(raw_secret.as_bytes());
        let new_credential_id = new_id("imcred", 24);
        let scopes_json = serde_json::to_value(&scopes)
            .map_err(|error| CloudError::internal(format!("scope encode failed: {error}")))?;
        insert_credential_row(
            &mut tx,
            admin,
            application_id,
            &environment,
            &new_credential_id,
            kind,
            &name,
            &new_secret_prefix,
            &secret_hash,
            &scopes_json,
            created_by,
            None,
        )?;
        insert_audit(
            &mut tx,
            admin,
            application_id,
            &environment,
            "credential.created",
            "iam-user",
            created_by,
            "credential",
            &new_credential_id,
        )?;
        let revoked = tx.execute(
            "UPDATE im_cloud_credentials \
             SET status = 'revoked', revoked_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND credential_id = $5 AND status = 'active'",
            &[
                &admin.tenant_id,
                &admin.organization_id,
                &application_id,
                &environment,
                &credential_id,
            ],
        )?;
        if revoked == 0 {
            return Err(CloudError::conflict(
                "only an active credential can be rotated",
            ));
        }
        insert_audit(
            &mut tx,
            admin,
            application_id,
            &environment,
            "credential.revoked",
            "iam-user",
            created_by,
            "credential",
            credential_id,
        )?;
        let created_row = tx
            .query_one(
                "SELECT credential.credential_id, credential.application_id, \
                        credential.environment, credential.kind, credential.name, \
                        credential.secret_prefix, detail.scopes_json, credential.status, \
                        credential.created_by, credential.created_at, credential.last_used_at, \
                        credential.expires_at, credential.revoked_at \
                 FROM im_cloud_credentials AS credential \
                 INNER JOIN im_cloud_credentials_detail AS detail \
                    ON detail.tenant_id = credential.tenant_id \
                   AND detail.organization_id = credential.organization_id \
                   AND detail.application_id = credential.application_id \
                   AND detail.environment = credential.environment \
                   AND detail.credential_id = credential.credential_id \
                 WHERE credential.tenant_id = $1 AND credential.organization_id = $2 \
                   AND credential.application_id = $3 AND credential.environment = $4 \
                   AND credential.credential_id = $5",
                &[
                    &admin.tenant_id,
                    &admin.organization_id,
                    &application_id,
                    &environment,
                    &new_credential_id,
                ],
            )?;
        let credential = credential_from_row(&created_row);
        tx.commit()?;
        Ok(CredentialSecretView {
            credential,
            secret: raw_secret,
        })
    }

    // -- credential verification (server keys) ---------------------------

    /// Resolves an application server key (`imsk_...`) to its exact
    /// application/environment scope. Client credentials never authenticate
    /// server API calls. The application and environment must be active.
    pub fn verify_server_key_sync(
        &self,
        raw_key: &str,
    ) -> Result<crate::model::VerifiedServerCredential, CloudError> {
        let raw_key = raw_key.trim();
        let (prefix, _) = raw_key
            .split_once('.')
            .ok_or_else(|| CloudError::unauthorized("invalid server key"))?;
        let scope_segments = prefix
            .strip_prefix("imsk_")
            .ok_or_else(|| CloudError::unauthorized("invalid server key"))?;
        let mut segments = scope_segments.split('~');
        let tenant_segment = segments
            .next()
            .ok_or_else(|| CloudError::unauthorized("invalid server key"))?;
        let organization_segment = segments
            .next()
            .ok_or_else(|| CloudError::unauthorized("invalid server key"))?;
        let random_segment = segments
            .next()
            .ok_or_else(|| CloudError::unauthorized("invalid server key"))?;
        if segments.next().is_some() || random_segment.is_empty() {
            return Err(CloudError::unauthorized("invalid server key"));
        }
        let tenant_id = String::from_utf8(
            base64url_decode(tenant_segment)
                .ok_or_else(|| CloudError::unauthorized("invalid server key"))?,
        )
        .map_err(|_| CloudError::unauthorized("invalid server key"))?;
        let organization_id = String::from_utf8(
            base64url_decode(organization_segment)
                .ok_or_else(|| CloudError::unauthorized("invalid server key"))?,
        )
        .map_err(|_| CloudError::unauthorized("invalid server key"))?;
        if tenant_id.trim().is_empty() || organization_id.trim().is_empty() {
            return Err(CloudError::unauthorized("invalid server key"));
        }
        let mut client = self.connection()?;
        let row = client
            .query_opt(
                "SELECT c.tenant_id, c.organization_id, c.application_id, c.environment, \
                        c.credential_id, c.kind, c.secret_hash, detail.scopes_json, c.status, \
                        c.expires_at, c.last_used_at, a.status AS app_status, e.status AS env_status \
                 FROM im_cloud_credentials c \
                 INNER JOIN im_cloud_credentials_detail AS detail \
                   ON detail.tenant_id = c.tenant_id \
                  AND detail.organization_id = c.organization_id \
                  AND detail.application_id = c.application_id \
                  AND detail.environment = c.environment \
                  AND detail.credential_id = c.credential_id \
                 JOIN im_cloud_applications a \
                   ON a.tenant_id = c.tenant_id AND a.organization_id = c.organization_id \
                  AND a.application_id = c.application_id \
                 JOIN im_cloud_application_environments e \
                   ON e.tenant_id = c.tenant_id AND e.organization_id = c.organization_id \
                  AND e.application_id = c.application_id AND e.environment = c.environment \
                 WHERE c.secret_prefix = $1 AND c.tenant_id = $2 \
                   AND c.organization_id = $3 AND c.kind = 'server'",
                &[&prefix, &tenant_id, &organization_id],
            )?
            .ok_or_else(|| CloudError::unauthorized("invalid server key"))?;
        let secret_hash: String = row.get("secret_hash");
        let expected = sha256_hash(raw_key.as_bytes());
        if !secure_compare(&secret_hash, &expected) {
            return Err(CloudError::unauthorized("invalid server key"));
        }
        let status: String = row.get("status");
        let app_status: String = row.get("app_status");
        let env_status: String = row.get("env_status");
        let expires_at: Option<DateTime<Utc>> = row.get("expires_at");
        if status != "active" {
            return Err(CloudError::unauthorized("server key has been revoked"));
        }
        if let Some(expires_at) = expires_at
            && expires_at <= Utc::now()
        {
            return Err(CloudError::unauthorized("server key has expired"));
        }
        if app_status != "active" || env_status != "active" {
            return Err(CloudError::forbidden(
                "the application or environment is disabled",
            ));
        }
        let scopes_json: Value = row.get("scopes_json");
        let scopes: Vec<String> = serde_json::from_value(scopes_json).unwrap_or_default();
        let credential_id: String = row.get("credential_id");
        // Last-used telemetry is best-effort and must not turn every
        // authenticated request into a write transaction that serializes on
        // the single credential row for an application. Touch at most once a
        // minute; freshness within that window is not correctness-relevant.
        let last_used_at: Option<DateTime<Utc>> = row.get("last_used_at");
        let touch_due = last_used_at
            .map(|last_used| Utc::now() - last_used >= Duration::seconds(60))
            .unwrap_or(true);
        if touch_due {
            // Telemetry write is best-effort: a failed touch must not fail an
            // otherwise valid credential resolution.
            let _ = client.execute(
                "UPDATE im_cloud_credentials SET last_used_at = NOW() \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND credential_id = $5",
                &[
                    &row.get::<_, String>("tenant_id"),
                    &row.get::<_, String>("organization_id"),
                    &row.get::<_, String>("application_id"),
                    &row.get::<_, String>("environment"),
                    &credential_id,
                ],
            );
        }
        Ok(crate::model::VerifiedServerCredential {
            scope: crate::model::AppScope {
                tenant_id: row.get("tenant_id"),
                organization_id: row.get("organization_id"),
                application_id: row.get("application_id"),
                environment: row.get("environment"),
            },
            credential_id,
            scopes,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn insert_credential_row<C: GenericClient>(
    client: &mut C,
    admin: &AdminScope,
    application_id: &str,
    environment: &str,
    credential_id: &str,
    kind: &str,
    name: &str,
    secret_prefix: &str,
    secret_hash: &str,
    scopes_json: &Value,
    created_by: &str,
    expires_at: Option<DateTime<Utc>>,
) -> Result<(), CloudError> {
    client.execute(
        "WITH inserted AS ( \
         INSERT INTO im_cloud_credentials \
         (tenant_id, organization_id, application_id, environment, credential_id, kind, name, \
          secret_prefix, secret_hash, scopes_json, created_by, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
         RETURNING tenant_id, organization_id, application_id, environment, credential_id, \
            scopes_json, created_at) \
         INSERT INTO im_cloud_credentials_detail \
         (tenant_id, organization_id, application_id, environment, credential_id, \
          scopes_json, created_at) \
         SELECT tenant_id, organization_id, application_id, environment, credential_id, \
            scopes_json, created_at FROM inserted \
         WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
        &[
            &admin.tenant_id,
            &admin.organization_id,
            &application_id,
            &environment,
            &credential_id,
            &kind,
            &name,
            &secret_prefix,
            &secret_hash,
            &scopes_json,
            &created_by,
            &expires_at,
        ],
    )?;
    Ok(())
}

pub(crate) fn insert_audit<C: GenericClient>(
    client: &mut C,
    admin: &AdminScope,
    application_id: &str,
    environment: &str,
    action: &str,
    actor_kind: &str,
    actor_id: &str,
    target_type: &str,
    target_id: &str,
) -> Result<(), CloudError> {
    client.execute(
        "WITH inserted AS ( \
         INSERT INTO im_cloud_audit_records \
         (tenant_id, organization_id, application_id, environment, audit_id, action, \
          actor_kind, actor_id, target_type, target_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         RETURNING tenant_id, organization_id, application_id, environment, audit_id, \
            metadata_json, created_at) \
         INSERT INTO im_cloud_audit_records_detail \
         (tenant_id, organization_id, application_id, environment, audit_id, metadata_json, \
          created_at) \
         SELECT tenant_id, organization_id, application_id, environment, audit_id, \
            metadata_json, created_at FROM inserted \
         WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
        &[
            &admin.tenant_id,
            &admin.organization_id,
            &application_id,
            &environment,
            &new_id("imaudit", 24),
            &action,
            &actor_kind,
            &actor_id,
            &target_type,
            &target_id,
        ],
    )?;
    Ok(())
}

fn load_environments<C: GenericClient>(
    client: &mut C,
    admin: &AdminScope,
    application_id: &str,
) -> Result<Vec<EnvironmentView>, CloudError> {
    let rows = client.query(
        &format!(
            "SELECT {ENVIRONMENT_COLUMNS} \
             FROM im_cloud_application_environments AS environment_row \
             {ENVIRONMENT_DETAIL_JOIN} \
             WHERE environment_row.tenant_id = $1 \
               AND environment_row.organization_id = $2 \
               AND environment_row.application_id = $3 \
             ORDER BY CASE environment_row.environment \
               WHEN 'development' THEN 1 WHEN 'test' THEN 2 ELSE 3 END"
        ),
        &[&admin.tenant_id, &admin.organization_id, &application_id],
    )?;
    Ok(rows.iter().map(environment_from_row).collect())
}

fn application_from_row(row: &postgres::Row) -> ApplicationView {
    ApplicationView {
        application_id: row.get("application_id"),
        app_key: row.get("app_key"),
        name: row.get("name"),
        description: row.get("description"),
        icon_url: row.get("icon_url"),
        app_type: row.get("app_type"),
        status: row.get("status"),
        environments: Vec::new(),
        created_by: row.get("created_by"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        disabled_at: row.get("disabled_at"),
    }
}

fn environment_from_row(row: &postgres::Row) -> EnvironmentView {
    EnvironmentView {
        environment: row.get("environment"),
        status: row.get("status"),
        settings: row.get("settings_json"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn credential_from_row(row: &postgres::Row) -> CredentialView {
    let scopes_json: Value = row.get("scopes_json");
    CredentialView {
        credential_id: row.get("credential_id"),
        application_id: row.get("application_id"),
        environment: row.get("environment"),
        kind: row.get("kind"),
        name: row.get("name"),
        secret_prefix: row.get("secret_prefix"),
        scopes: serde_json::from_value(scopes_json).unwrap_or_default(),
        status: row.get("status"),
        created_by: row.get("created_by"),
        created_at: row.get("created_at"),
        last_used_at: row.get("last_used_at"),
        expires_at: row.get("expires_at"),
        revoked_at: row.get("revoked_at"),
    }
}

pub(crate) fn normalize_environment(value: &str) -> Result<String, CloudError> {
    let normalized = value.trim().to_ascii_lowercase();
    if !crate::model::is_cloud_environment(&normalized) {
        return Err(CloudError::bad_request(
            "environment must be development, test, or production",
        ));
    }
    Ok(normalized)
}

pub(crate) fn normalize_limit(
    limit: i64,
    default: i64,
    max: i64,
) -> Result<i64, CloudError> {
    if limit == 0 {
        return Ok(default);
    }
    if limit < 0 || limit > max {
        return Err(CloudError::bad_request(format!(
            "limit must be between 1 and {max}"
        )));
    }
    Ok(limit)
}

pub(crate) fn normalize_app_key(value: &str) -> Result<String, CloudError> {
    let value = value.trim();
    if !(3..=64).contains(&value.len()) {
        return Err(CloudError::bad_request(
            "app key must be 3 to 64 characters",
        ));
    }
    let mut chars = value.chars();
    let first = chars.next().unwrap_or_default();
    if !first.is_ascii_lowercase()
        || !chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err(CloudError::bad_request(
            "app key must start with a lowercase letter and contain only lowercase letters, digits, underscores, or hyphens",
        ));
    }
    Ok(value.to_owned())
}

pub(crate) fn normalize_name(
    value: &str,
    max: usize,
    field: &str,
) -> Result<String, CloudError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max {
        return Err(CloudError::bad_request(format!(
            "{field} must be 1 to {max} characters"
        )));
    }
    if value.chars().any(char::is_control) {
        return Err(CloudError::bad_request(format!(
            "{field} must not contain control characters"
        )));
    }
    Ok(value.to_owned())
}

pub(crate) fn normalize_optional_text(
    value: Option<&str>,
    max: usize,
    field: &str,
) -> Result<Option<String>, CloudError> {
    match value {
        None => Ok(None),
        Some(value) => {
            let trimmed = value.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > max || trimmed.chars().any(char::is_control) {
                return Err(CloudError::bad_request(format!(
                    "{field} must be at most {max} characters without control characters"
                )));
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

pub(crate) fn normalize_object(
    value: Option<Value>,
    field: &str,
) -> Result<Value, CloudError> {
    match value {
        None => Ok(serde_json::json!({})),
        Some(Value::Object(_)) => Ok(value.unwrap_or_else(|| serde_json::json!({}))),
        Some(_) => Err(CloudError::bad_request(format!(
            "{field} must be a JSON object"
        ))),
    }
}

pub(crate) fn normalize_token(
    value: &str,
    max: usize,
    field: &str,
) -> Result<String, CloudError> {
    let value = value.trim();
    if value.is_empty() || value.len() > max {
        return Err(CloudError::bad_request(format!(
            "{field} must be 1 to {max} characters"
        )));
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.'))
    {
        return Err(CloudError::bad_request(format!(
            "{field} may contain only lowercase letters, digits, underscores, hyphens, and dots"
        )));
    }
    Ok(value.to_owned())
}
