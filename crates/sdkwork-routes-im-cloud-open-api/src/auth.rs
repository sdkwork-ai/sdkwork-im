//! Request-context resolver for the IM Cloud Open API.
//!
//! Application server keys (`X-API-Key`) and application user tokens
//! (`Authorization: Bearer`) are IM Cloud credentials. They resolve to a
//! standard SDKWork `WebRequestPrincipal` whose `app_id` is the IM
//! application id and whose `environment` is the application environment.

use async_trait::async_trait;
use im_cloud_service::{
    CloudError, CloudErrorKind, CloudService, VerifiedServerCredential, VerifiedUserSession,
    spawn_cloud,
};
use sdkwork_web_core::{
    WebAuthLevel, WebDeploymentMode, WebEnvironment, WebFrameworkError, WebLoginScope,
    WebRequestContextResolver, WebRequestPrincipal, WebSubjectType,
};

#[derive(Clone)]
pub struct ImCloudOpenApiResolver {
    service: CloudService,
}

impl ImCloudOpenApiResolver {
    pub fn new(service: CloudService) -> Self {
        Self { service }
    }
}

#[async_trait]
impl WebRequestContextResolver for ImCloudOpenApiResolver {
    fn uses_verified_signatures(&self) -> bool {
        true
    }

    fn uses_custom_dual_token_credentials(&self) -> bool {
        true
    }

    async fn resolve_api_key(&self, raw_api_key: &str) -> Result<WebRequestPrincipal, WebFrameworkError> {
        let service = self.service.clone();
        let raw = raw_api_key.to_owned();
        match spawn_cloud(move || service.verify_server_key_sync(&raw)).await {
            Ok(credential) => Ok(principal_from_server_credential(&credential)),
            Err(error) => Err(auth_error(error)),
        }
    }

    async fn resolve_dual_token(
        &self,
        raw_auth_token: &str,
        raw_access_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        // IM Cloud client requests carry the application user token in both
        // halves of the SDKWork dual-token header pair. Both halves must be
        // present and identical; the token is then verified as a user session.
        if raw_auth_token.is_empty()
            || raw_access_token.is_empty()
            || raw_auth_token != raw_access_token
        {
            return Err(WebFrameworkError::invalid_credentials(
                "IM Cloud client requests require the same application user token in Authorization and Access-Token",
            ));
        }
        self.resolve_oauth_bearer(raw_auth_token).await
    }

    async fn resolve_access_token(
        &self,
        _raw_access_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        Err(WebFrameworkError::invalid_credentials(
            "this surface accepts only IM Cloud application credentials",
        ))
    }

    async fn resolve_oauth_bearer(
        &self,
        raw_bearer_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        let service = self.service.clone();
        let raw = raw_bearer_token.to_owned();
        match spawn_cloud(move || service.verify_user_token_sync(&raw)).await {
            Ok(session) => Ok(principal_from_user_session(&session)),
            Err(error) => Err(auth_error(error)),
        }
    }

    async fn resolve_bearer_auth_token(
        &self,
        raw_bearer_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        self.resolve_oauth_bearer(raw_bearer_token).await
    }
}

pub fn auth_error(error: CloudError) -> WebFrameworkError {
    let message = error.message().to_owned();
    match error.kind() {
        CloudErrorKind::BadRequest => WebFrameworkError::bad_request(message),
        CloudErrorKind::Unauthorized => WebFrameworkError::invalid_credentials(message),
        CloudErrorKind::Forbidden => WebFrameworkError::forbidden(message),
        CloudErrorKind::NotFound => WebFrameworkError::not_found(message),
        CloudErrorKind::Conflict => WebFrameworkError::conflict(message),
        CloudErrorKind::Unavailable => WebFrameworkError::dependency_unavailable(message),
        CloudErrorKind::Internal => WebFrameworkError::internal_server_error(message),
    }
}

pub fn cloud_environment_to_web(value: &str) -> Option<WebEnvironment> {
    match value {
        "development" => Some(WebEnvironment::Dev),
        "test" => Some(WebEnvironment::Test),
        "production" => Some(WebEnvironment::Prod),
        _ => None,
    }
}

pub fn web_environment_to_cloud(value: &WebEnvironment) -> Option<&'static str> {
    match value {
        WebEnvironment::Dev => Some("development"),
        WebEnvironment::Test => Some("test"),
        WebEnvironment::Prod => Some("production"),
    }
}

fn login_scope_for(organization_id: &str) -> WebLoginScope {
    if organization_id == "0" {
        WebLoginScope::Tenant
    } else {
        WebLoginScope::Organization
    }
}

fn principal_from_server_credential(credential: &VerifiedServerCredential) -> WebRequestPrincipal {
    let environment = cloud_environment_to_web(&credential.scope.environment)
        .unwrap_or(WebEnvironment::Dev);
    WebRequestPrincipal::builder()
        .tenant_id(credential.scope.tenant_id.clone())
        .organization_id(Some(credential.scope.organization_id.clone()))
        .login_scope(login_scope_for(&credential.scope.organization_id))
        .user_id(credential.credential_id.clone())
        .session_id(None)
        .app_id(credential.scope.application_id.clone())
        .environment(environment)
        .deployment_mode(WebDeploymentMode::Saas)
        .auth_level(WebAuthLevel::ApiKey)
        .data_scope(vec!["application".to_owned()])
        .permission_scope(credential.scopes.clone())
        .subject_type(WebSubjectType::ApiKey)
        .api_key_id(Some(credential.credential_id.clone()))
        .display_name(Some("IM Cloud application server key".to_owned()))
        .build()
}

fn principal_from_user_session(session: &VerifiedUserSession) -> WebRequestPrincipal {
    let environment = cloud_environment_to_web(&session.scope.app.environment)
        .unwrap_or(WebEnvironment::Dev);
    WebRequestPrincipal::builder()
        .tenant_id(session.scope.app.tenant_id.clone())
        .organization_id(Some(session.scope.app.organization_id.clone()))
        .login_scope(login_scope_for(&session.scope.app.organization_id))
        .user_id(session.scope.user_id.clone())
        .session_id(Some(session.session_id.clone()))
        .app_id(session.scope.app.application_id.clone())
        .environment(environment)
        .deployment_mode(WebDeploymentMode::Saas)
        .auth_level(WebAuthLevel::Password)
        .data_scope(vec!["application".to_owned()])
        .permission_scope(vec!["im.client".to_owned()])
        .subject_type(WebSubjectType::User)
        .display_name(Some("IM Cloud application user".to_owned()))
        .build()
}
