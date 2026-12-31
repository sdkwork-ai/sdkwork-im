//! IM Cloud Backend API handlers: developer console application management.

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Extension, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use im_app_context::AppContext;
use im_cloud_service::{
    AdminScope, AppScope, AppUserView, ApplicationView, CloudError, CloudErrorKind, CloudService,
    CreateApplicationRequest, CreateCredentialRequest, CreateUserRequest, CredentialSecretView,
    CredentialView, CursorPage, EnvironmentView, PageInfo, UpdateApplicationRequest,
    UpdateUserRequest, UsageSummaryView, spawn_cloud,
};
use serde::{Deserialize, Serialize};
use sdkwork_routes_web_framework_backend_api::response::{
    ApiProblem, created_json, finish_api_json,
};
use sdkwork_web_core::{WebFrameworkError, WebRequestContext};

use crate::paths;

pub fn build_api_router(service: CloudService) -> Router {
    Router::new()
        .route(
            paths::APPLICATIONS,
            get(list_applications).post(create_application),
        )
        .route(
            paths::APPLICATION,
            get(get_application).patch(update_application),
        )
        .route(paths::ENVIRONMENTS, get(list_environments))
        .route(
            paths::CREDENTIALS,
            get(list_credentials).post(create_credential),
        )
        .route(paths::CREDENTIAL_REVOKE, post(revoke_credential))
        .route(paths::CREDENTIAL_ROTATE, post(rotate_credential))
        .route(paths::USERS, get(list_users).post(create_user))
        .route(paths::USER, get(get_user).patch(update_user))
        .route(paths::USAGE, get(get_usage))
        .with_state(service)
}

fn problem(error: CloudError) -> ApiProblem {
    let message = error.message().to_owned();
    let framework = match error.kind() {
        CloudErrorKind::BadRequest => WebFrameworkError::bad_request(message),
        CloudErrorKind::Unauthorized => WebFrameworkError::invalid_credentials(message),
        CloudErrorKind::Forbidden => WebFrameworkError::forbidden(message),
        CloudErrorKind::NotFound => WebFrameworkError::not_found(message),
        CloudErrorKind::Conflict => WebFrameworkError::conflict(message),
        CloudErrorKind::Unavailable => WebFrameworkError::dependency_unavailable(message),
        CloudErrorKind::Internal => WebFrameworkError::internal_server_error(message),
    };
    ApiProblem::from_web_framework(framework)
}

fn invalid_query() -> CloudError {
    CloudError::bad_request("query parameters are invalid")
}

#[derive(Serialize)]
struct ItemResponse<T> {
    item: T,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CommandResponse {
    accepted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    resource_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
}

impl CommandResponse {
    fn accepted(resource_id: Option<String>, status: &str) -> Self {
        Self {
            accepted: true,
            resource_id,
            status: Some(status.to_owned()),
        }
    }
}

/// Credential rotation is a command that also returns the one-time plaintext
/// of the newly created replacement credential.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CredentialRotationResponse {
    accepted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    resource_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    credential: CredentialView,
    secret: String,
}

fn finish_item<T: Serialize>(ctx: &WebRequestContext, result: Result<T, CloudError>) -> Response {
    finish_api_json(
        ctx,
        result.map(|item| ItemResponse { item }).map_err(problem),
    )
}

fn finish_created<T: Serialize>(
    ctx: &WebRequestContext,
    result: Result<T, CloudError>,
) -> Response {
    match result {
        Ok(item) => created_json(ctx, ItemResponse { item })
            .unwrap_or_else(|problem| problem.into_response_for(ctx)),
        Err(error) => problem(error).into_response_for(ctx),
    }
}

fn invalid_path() -> CloudError {
    CloudError::bad_request("path parameters are invalid")
}

fn invalid_body() -> CloudError {
    CloudError::bad_request("request body is invalid")
}

fn admin_scope(auth: &AppContext) -> Result<AdminScope, CloudError> {
    if auth.tenant_id.trim().is_empty() || auth.organization_id.trim().is_empty() {
        return Err(CloudError::forbidden(
            "a verified tenant and organization scope is required for IM Cloud management",
        ));
    }
    Ok(AdminScope::new(
        auth.tenant_id.clone(),
        auth.organization_id.clone(),
    ))
}

fn app_scope(
    admin: &AdminScope,
    application_id: &str,
    environment: &str,
) -> Result<AppScope, CloudError> {
    Ok(AppScope::new(
        admin.tenant_id.clone(),
        admin.organization_id.clone(),
        application_id,
        environment,
    ))
}

fn single_page<T>(items: Vec<T>) -> CursorPage<T> {
    CursorPage {
        items,
        page_info: PageInfo::complete(),
    }
}

#[derive(Debug, Default, Deserialize)]
struct ListQuery {
    #[serde(rename = "page_size")]
    limit: Option<i64>,
    cursor: Option<String>,
    status: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct UsageQuery {
    period: Option<String>,
}

async fn list_applications(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let result: Result<CursorPage<ApplicationView>, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.list_applications_sync(&admin, limit, query.cursor.as_deref())
        })
        .await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn create_application(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    payload: Result<axum::Json<CreateApplicationRequest>, JsonRejection>,
) -> Response {
    let result: Result<ApplicationView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let actor = auth.user_id.clone();
        let service = service.clone();
        let view =
            spawn_cloud(move || service.create_application_sync(&admin, &request, &actor)).await?;
        Ok(view)
    }
    .await;
    finish_created(&ctx, result)
}

async fn get_application(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<ApplicationView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path(application_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let view =
            spawn_cloud(move || service.get_application_sync(&admin, &application_id)).await?;
        Ok(view)
    }
    .await;
    finish_item(&ctx, result)
}

async fn update_application(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<UpdateApplicationRequest>, JsonRejection>,
) -> Response {
    let result: Result<ApplicationView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path(application_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let actor = auth.user_id.clone();
        let service = service.clone();
        let view = spawn_cloud(move || {
            service.update_application_sync(&admin, &application_id, &request, &actor)
        })
        .await?;
        Ok(view)
    }
    .await;
    finish_item(&ctx, result)
}

async fn list_environments(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<CursorPage<EnvironmentView>, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path(application_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let environments =
            spawn_cloud(move || service.list_environments_sync(&admin, &application_id)).await?;
        Ok(single_page(environments))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn list_credentials(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: Result<CursorPage<CredentialView>, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment)) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let credentials = spawn_cloud(move || {
            service.list_credentials_sync(&admin, &application_id, &environment)
        })
        .await?;
        Ok(single_page(credentials))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn create_credential(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<axum::Json<CreateCredentialRequest>, JsonRejection>,
) -> Response {
    let result: Result<CredentialSecretView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment)) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let actor = auth.user_id.clone();
        let service = service.clone();
        let created = spawn_cloud(move || {
            service.create_credential_sync(
                &admin,
                &application_id,
                &environment,
                &request,
                &actor,
            )
        })
        .await?;
        Ok(created)
    }
    .await;
    finish_created(&ctx, result)
}

async fn revoke_credential(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result: Result<CommandResponse, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment, credential_id)) = path.map_err(|_| invalid_path())?;
        let actor = auth.user_id.clone();
        let service = service.clone();
        let revoked = spawn_cloud(move || {
            service.revoke_credential_sync(
                &admin,
                &application_id,
                &environment,
                &credential_id,
                &actor,
            )
        })
        .await?;
        Ok(CommandResponse::accepted(
            Some(revoked.credential_id),
            "revoked",
        ))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn rotate_credential(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result: Result<CredentialRotationResponse, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment, credential_id)) = path.map_err(|_| invalid_path())?;
        let actor = auth.user_id.clone();
        let service = service.clone();
        let rotated = spawn_cloud(move || {
            service.rotate_credential_sync(
                &admin,
                &application_id,
                &environment,
                &credential_id,
                &actor,
            )
        })
        .await?;
        let resource_id = rotated.credential.credential_id.clone();
        Ok(CredentialRotationResponse {
            accepted: true,
            resource_id: Some(resource_id),
            status: Some("rotated".to_owned()),
            credential: rotated.credential,
            secret: rotated.secret,
        })
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn list_users(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let result: Result<CursorPage<AppUserView>, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment)) = path.map_err(|_| invalid_path())?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let scope = app_scope(&admin, &application_id, &environment)?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.get_application_sync(&admin, &application_id)?;
            service.list_users_sync(
                &scope,
                limit,
                query.cursor.as_deref(),
                query.status.as_deref(),
            )
        })
        .await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn create_user(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<axum::Json<CreateUserRequest>, JsonRejection>,
) -> Response {
    let result: Result<AppUserView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment)) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let scope = app_scope(&admin, &application_id, &environment)?;
        let actor = auth.user_id.clone();
        let service = service.clone();
        let user = spawn_cloud(move || {
            service.get_application_sync(&admin, &application_id)?;
            service.create_user_with_actor_sync(&scope, &request, "iam-user", &actor)
        })
        .await?;
        Ok(user)
    }
    .await;
    finish_created(&ctx, result)
}

async fn get_user(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let result: Result<AppUserView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment, user_id)) = path.map_err(|_| invalid_path())?;
        let scope = app_scope(&admin, &application_id, &environment)?;
        let service = service.clone();
        let user = spawn_cloud(move || {
            service.get_application_sync(&admin, &application_id)?;
            service.get_user_sync(&scope, &user_id)
        })
        .await?;
        Ok(user)
    }
    .await;
    finish_item(&ctx, result)
}

async fn update_user(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String, String)>, PathRejection>,
    payload: Result<axum::Json<UpdateUserRequest>, JsonRejection>,
) -> Response {
    let result: Result<AppUserView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment, user_id)) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let scope = app_scope(&admin, &application_id, &environment)?;
        let actor = auth.user_id.clone();
        let service = service.clone();
        let user = spawn_cloud(move || {
            service.get_application_sync(&admin, &application_id)?;
            service.update_user_with_actor_sync(&scope, &user_id, &request, "iam-user", &actor)
        })
        .await?;
        Ok(user)
    }
    .await;
    finish_item(&ctx, result)
}

async fn get_usage(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    Extension(auth): Extension<AppContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let result: Result<UsageSummaryView, CloudError> = async {
        let admin = admin_scope(&auth)?;
        let Path((application_id, environment)) = path.map_err(|_| invalid_path())?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let scope = app_scope(&admin, &application_id, &environment)?;
        let service = service.clone();
        let summary = spawn_cloud(move || {
            service.get_application_sync(&admin, &application_id)?;
            service.usage_summary_sync(&scope, query.period.as_deref())
        })
        .await?;
        Ok(summary)
    }
    .await;
    finish_item(&ctx, result)
}
