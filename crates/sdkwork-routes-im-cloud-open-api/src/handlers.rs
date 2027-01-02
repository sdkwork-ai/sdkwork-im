//! IM Cloud Open API handlers: customer server integration and end-user SDK.

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Extension, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use im_cloud_service::{
    AddMembersRequest, AppScope, AppUserView, CloudError, CloudErrorKind, CloudService,
    ConversationMemberView, ConversationPreferencesRequest, ConversationPreferencesView,
    ConversationView, CreateDirectConversationRequest, CreateGameRoomRequest,
    CreateGroupConversationRequest, CreateUserRequest, CursorPage, DeviceView,
    EditMessageRequest, GameRoomView, IssueTokenRequest, MarkReadRequest, MessagePageView,
    MessageView, PageInfo, SendMessageRequest, SyncEventPageView, TokenView,
    TransferOwnerRequest, UpdateConversationRequest, UpdateGameRoomRequest, UpdateMemberRequest,
    UpdateUserRequest, UsageSummaryView, UserScope, spawn_cloud,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sdkwork_routes_web_framework_backend_api::response::{
    ApiProblem, created_json, finish_api_json, no_content,
};
use sdkwork_web_core::{
    WebAuthLevel, WebFrameworkError, WebRequestContext, WebRequestPrincipal,
};

use crate::auth::web_environment_to_cloud;
use crate::paths;

pub fn build_api_router(service: CloudService) -> Router {
    Router::new()
        // Server API: application server key.
        .route(paths::USERS, get(list_users).post(create_user))
        .route(paths::USER, get(get_user).patch(update_user))
        .route(paths::USER_TOKENS, post(issue_user_token))
        .route(paths::CONVERSATION, get(get_conversation))
        .route(
            paths::CONVERSATION_MESSAGES,
            get(list_messages).post(send_message),
        )
        .route(paths::CONVERSATION_GROUPS, post(create_group))
        .route(
            paths::GAME_ROOMS,
            get(list_game_rooms).post(create_game_room),
        )
        .route(
            paths::GAME_ROOM,
            get(get_game_room)
                .patch(update_game_room)
                .delete(dissolve_game_room),
        )
        .route(paths::USAGE, get(get_usage))
        // Client API: application user token.
        .route(paths::CLIENT_ME, get(me))
        .route(paths::CLIENT_CONVERSATIONS, get(list_conversations))
        .route(paths::CLIENT_DIRECT_CONVERSATION, post(create_direct))
        .route(paths::CLIENT_GROUP_CONVERSATION, post(create_client_group))
        .route(
            paths::CLIENT_CONVERSATION,
            get(get_client_conversation).patch(update_conversation),
        )
        .route(
            paths::CLIENT_CONVERSATION_MESSAGES,
            get(list_client_messages).post(send_client_message),
        )
        .route(
            paths::CLIENT_CONVERSATION_MESSAGE,
            axum::routing::patch(edit_message),
        )
        .route(paths::CLIENT_MESSAGE_RECALL, post(recall_message))
        .route(paths::CLIENT_CONVERSATION_READ, post(mark_read))
        .route(
            paths::CLIENT_CONVERSATION_MEMBERS,
            get(list_members).post(add_members),
        )
        .route(
            paths::CLIENT_CONVERSATION_MEMBER,
            axum::routing::patch(update_member).delete(remove_member),
        )
        .route(paths::CLIENT_CONVERSATION_LEAVE, post(leave_conversation))
        .route(
            paths::CLIENT_CONVERSATION_DISSOLVE,
            post(dissolve_conversation),
        )
        .route(
            paths::CLIENT_CONVERSATION_TRANSFER,
            post(transfer_owner),
        )
        .route(
            paths::CLIENT_CONVERSATION_PREFERENCES,
            axum::routing::put(set_preferences),
        )
        .route(paths::CLIENT_SYNC, get(list_sync_events))
        .route(paths::CLIENT_DEVICES, get(list_devices))
        .route(paths::CLIENT_DEVICE, axum::routing::delete(revoke_device))
        .route(paths::CLIENT_SESSION_REVOKE, post(revoke_session))
        .route(paths::CLIENT_LOGOUT, post(logout))
        .route(paths::CLIENT_GAME_ROOMS, get(list_client_game_rooms))
        .route(paths::CLIENT_GAME_ROOM_JOIN, post(join_game_room))
        .route(paths::CLIENT_GAME_ROOM_LEAVE, post(leave_game_room))
        .with_state(service)
}

// ---------------------------------------------------------------------------
// Problem mapping and principal helpers
// ---------------------------------------------------------------------------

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

/// Single-resource success (`data.item`).
fn finish_item<T: Serialize>(
    ctx: &WebRequestContext,
    result: Result<T, CloudError>,
) -> Response {
    finish_api_json(
        ctx,
        result.map(|item| ItemResponse { item }).map_err(problem),
    )
}

/// Create success (`201`, `data.item`).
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

/// Delete success (`204`, no body).
fn finish_deleted<T>(ctx: &WebRequestContext, result: Result<T, CloudError>) -> Response {
    match result {
        Ok(_) => no_content(ctx).unwrap_or_else(|problem| problem.into_response_for(ctx)),
        Err(error) => problem(error).into_response_for(ctx),
    }
}

fn invalid_query() -> CloudError {
    CloudError::bad_request("query parameters are invalid")
}

fn invalid_path() -> CloudError {
    CloudError::bad_request("path parameters are invalid")
}

fn invalid_body() -> CloudError {
    CloudError::bad_request("request body is invalid")
}

fn principal(ctx: &WebRequestContext) -> Result<&WebRequestPrincipal, CloudError> {
    ctx.principal().ok_or_else(|| {
        CloudError::unauthorized("a verified IM Cloud application credential is required")
    })
}

fn app_scope_from_principal(principal: &WebRequestPrincipal) -> Result<AppScope, CloudError> {
    let environment = web_environment_to_cloud(&principal.app.environment).ok_or_else(|| {
        CloudError::unauthorized("the credential does not resolve to a supported environment")
    })?;
    if principal.tenant_id().is_empty() || principal.app_id().is_empty() {
        return Err(CloudError::unauthorized(
            "the credential does not resolve to a complete application scope",
        ));
    }
    Ok(AppScope {
        tenant_id: principal.tenant_id().to_owned(),
        organization_id: principal.organization_scope(),
        application_id: principal.app_id().to_owned(),
        environment: environment.to_owned(),
    })
}

fn server_scope(ctx: &WebRequestContext) -> Result<AppScope, CloudError> {
    let principal = principal(ctx)?;
    if principal.auth_level() != WebAuthLevel::ApiKey {
        return Err(CloudError::forbidden(
            "this operation requires an IM Cloud application server key",
        ));
    }
    app_scope_from_principal(principal)
}

fn client_user(ctx: &WebRequestContext) -> Result<UserScope, CloudError> {
    let principal = principal(ctx)?;
    if principal.auth_level() == WebAuthLevel::ApiKey {
        return Err(CloudError::forbidden(
            "this operation requires an IM Cloud application user token",
        ));
    }
    if principal.user_id().is_empty() || principal.session_id().is_none() {
        return Err(CloudError::unauthorized(
            "the credential does not resolve to an application user session",
        ));
    }
    Ok(UserScope {
        app: app_scope_from_principal(principal)?,
        user_id: principal.user_id().to_owned(),
    })
}

fn current_session_id(ctx: &WebRequestContext) -> Result<String, CloudError> {
    principal(ctx)?
        .session_id()
        .map(str::to_owned)
        .ok_or_else(|| CloudError::unauthorized("the credential has no active session"))
}

fn parse_optional_seq(value: Option<&str>, field: &str) -> Result<Option<i64>, CloudError> {
    let Some(raw) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    let parsed = raw.parse::<i64>().map_err(|_| {
        CloudError::bad_request(format!("{field} must be a decimal int64 string"))
    })?;
    if parsed < 0 {
        return Err(CloudError::bad_request(format!(
            "{field} must not be negative"
        )));
    }
    Ok(Some(parsed))
}

// ---------------------------------------------------------------------------
// Query shapes
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
struct ListQuery {
    #[serde(rename = "page_size")]
    limit: Option<i64>,
    cursor: Option<String>,
    status: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct MessageQuery {
    #[serde(rename = "page_size")]
    limit: Option<i64>,
    before_seq: Option<String>,
    after_seq: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct SyncQuery {
    since: Option<String>,
    #[serde(rename = "page_size")]
    limit: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
struct UsageQuery {
    period: Option<String>,
}

// ---------------------------------------------------------------------------
// Server API
// ---------------------------------------------------------------------------

async fn list_users(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let result: Result<CursorPage<AppUserView>, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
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
    payload: Result<axum::Json<CreateUserRequest>, JsonRejection>,
) -> Response {
    let result: Result<AppUserView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let actor_id = principal(&ctx)?.user_id().to_owned();
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let user = spawn_cloud(move || {
            service.create_user_with_actor_sync(&scope, &request, "api-key", &actor_id)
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
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<AppUserView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Path(user_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let user = spawn_cloud(move || service.get_user_sync(&scope, &user_id)).await?;
        Ok(user)
    }
    .await;
    finish_item(&ctx, result)
}

async fn update_user(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<UpdateUserRequest>, JsonRejection>,
) -> Response {
    let result: Result<AppUserView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let actor_id = principal(&ctx)?.user_id().to_owned();
        let Path(user_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let user = spawn_cloud(move || {
            service.update_user_with_actor_sync(&scope, &user_id, &request, "api-key", &actor_id)
        })
        .await?;
        Ok(user)
    }
    .await;
    finish_item(&ctx, result)
}

async fn issue_user_token(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<IssueTokenRequest>, JsonRejection>,
) -> Response {
    let result: Result<TokenView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let actor_id = principal(&ctx)?.user_id().to_owned();
        let Path(user_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let token = spawn_cloud(move || {
            service.issue_user_token_with_actor_sync(
                &scope, &user_id, &request, "api-key", &actor_id,
            )
        })
        .await?;
        Ok(token)
    }
    .await;
    finish_created(&ctx, result)
}

async fn get_conversation(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let conversation = spawn_cloud(move || {
            service.get_conversation_for_app_sync(&scope, &conversation_id)
        })
        .await?;
        Ok(conversation)
    }
    .await;
    finish_item(&ctx, result)
}

async fn list_messages(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<MessageQuery>, QueryRejection>,
) -> Response {
    let result: Result<MessagePageView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let before_seq = parse_optional_seq(query.before_seq.as_deref(), "beforeSeq")?;
        let after_seq = parse_optional_seq(query.after_seq.as_deref(), "afterSeq")?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.list_messages_for_app_sync(
                &scope,
                &conversation_id,
                limit,
                before_seq,
                after_seq,
            )
        })
        .await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn send_message(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<SendMessageRequest>, JsonRejection>,
) -> Response {
    let result: Result<MessageView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let sender_user_id = request
            .sender_user_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let sender_kind = if sender_user_id.is_some() {
            "user"
        } else {
            "system"
        };
        let service = service.clone();
        let message = spawn_cloud(move || {
            service.send_message_as_app_sync(
                &scope,
                &conversation_id,
                sender_kind,
                sender_user_id.as_deref(),
                &request,
            )
        })
        .await?;
        Ok(message)
    }
    .await;
    finish_created(&ctx, result)
}

async fn create_group(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    payload: Result<axum::Json<CreateGroupConversationRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let owner_user_id = request.owner_user_id.clone().ok_or_else(|| {
            CloudError::bad_request("ownerUserId is required when the server creates a group")
        })?;
        let creator = UserScope::new(scope, owner_user_id);
        let service = service.clone();
        let conversation = spawn_cloud(move || {
            service.create_group_conversation_sync(&creator, &request, true)
        })
        .await?;
        Ok(conversation)
    }
    .await;
    finish_created(&ctx, result)
}

async fn list_game_rooms(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let result: Result<CursorPage<GameRoomView>, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.list_game_rooms_sync(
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

async fn create_game_room(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    payload: Result<axum::Json<CreateGameRoomRequest>, JsonRejection>,
) -> Response {
    let result: Result<GameRoomView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let actor_id = principal(&ctx)?.user_id().to_owned();
        let actor_id = if actor_id.trim().is_empty() {
            "api-key".to_owned()
        } else {
            actor_id
        };
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let room = spawn_cloud(move || {
            service.create_game_room_sync(&scope, &request, &actor_id)
        })
        .await?;
        Ok(room)
    }
    .await;
    finish_created(&ctx, result)
}

async fn get_game_room(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<GameRoomView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Path(room_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let room = spawn_cloud(move || service.get_game_room_sync(&scope, &room_id)).await?;
        Ok(room)
    }
    .await;
    finish_item(&ctx, result)
}

async fn update_game_room(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<UpdateGameRoomRequest>, JsonRejection>,
) -> Response {
    let result: Result<GameRoomView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let actor_id = principal(&ctx)?.user_id().to_owned();
        let actor_id = if actor_id.trim().is_empty() {
            "api-key".to_owned()
        } else {
            actor_id
        };
        let Path(room_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let room = spawn_cloud(move || {
            service.update_game_room_sync(&scope, &room_id, &request, &actor_id)
        })
        .await?;
        Ok(room)
    }
    .await;
    finish_item(&ctx, result)
}

async fn dissolve_game_room(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<(), CloudError> = async {
        let scope = server_scope(&ctx)?;
        let actor_id = principal(&ctx)?.user_id().to_owned();
        let actor_id = if actor_id.trim().is_empty() {
            "api-key".to_owned()
        } else {
            actor_id
        };
        let Path(room_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        spawn_cloud(move || service.dissolve_game_room_sync(&scope, &room_id, &actor_id)).await?;
        Ok(())
    }
    .await;
    finish_deleted(&ctx, result)
}

async fn list_client_game_rooms(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let result: Result<CursorPage<GameRoomView>, CloudError> = async {
        let user = client_user(&ctx)?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.list_game_rooms_sync(&user.app, limit, query.cursor.as_deref(), Some("active"))
        })
        .await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn join_game_room(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<GameRoomView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(room_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let room = spawn_cloud(move || service.join_game_room_sync(&user, &room_id)).await?;
        Ok(room)
    }
    .await;
    finish_item(&ctx, result)
}

async fn leave_game_room(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<GameRoomView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(room_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let room = spawn_cloud(move || service.leave_game_room_sync(&user, &room_id)).await?;
        Ok(room)
    }
    .await;
    finish_item(&ctx, result)
}

async fn get_usage(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let result: Result<UsageSummaryView, CloudError> = async {
        let scope = server_scope(&ctx)?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let service = service.clone();
        let summary =
            spawn_cloud(move || service.usage_summary_sync(&scope, query.period.as_deref()))
                .await?;
        Ok(summary)
    }
    .await;
    finish_item(&ctx, result)
}

// ---------------------------------------------------------------------------
// Client API
// ---------------------------------------------------------------------------

async fn me(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
) -> Response {
    let result: Result<AppUserView, CloudError> = async {
        let user = client_user(&ctx)?;
        let service = service.clone();
        let profile = spawn_cloud(move || service.get_user_sync(&user.app, &user.user_id)).await?;
        Ok(profile)
    }
    .await;
    finish_item(&ctx, result)
}

async fn create_direct(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    payload: Result<axum::Json<CreateDirectConversationRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let user = client_user(&ctx)?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let conversation =
            spawn_cloud(move || service.create_direct_conversation_sync(&user, &request.peer_user_id))
                .await?;
        Ok(conversation)
    }
    .await;
    finish_created(&ctx, result)
}

async fn create_client_group(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    payload: Result<axum::Json<CreateGroupConversationRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let user = client_user(&ctx)?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let conversation =
            spawn_cloud(move || service.create_group_conversation_sync(&user, &request, false))
                .await?;
        Ok(conversation)
    }
    .await;
    finish_created(&ctx, result)
}

async fn list_conversations(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let result: Result<CursorPage<ConversationView>, CloudError> = async {
        let user = client_user(&ctx)?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.list_conversations_sync(&user, limit, query.cursor.as_deref())
        })
        .await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn get_client_conversation(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let conversation =
            spawn_cloud(move || service.get_conversation_sync(&user, &conversation_id)).await?;
        Ok(conversation)
    }
    .await;
    finish_item(&ctx, result)
}

async fn update_conversation(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<UpdateConversationRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let conversation = spawn_cloud(move || {
            service.update_conversation_sync(&user, &conversation_id, &request)
        })
        .await?;
        Ok(conversation)
    }
    .await;
    finish_item(&ctx, result)
}

async fn list_client_messages(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<MessageQuery>, QueryRejection>,
) -> Response {
    let result: Result<MessagePageView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let before_seq = parse_optional_seq(query.before_seq.as_deref(), "beforeSeq")?;
        let after_seq = parse_optional_seq(query.after_seq.as_deref(), "afterSeq")?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.list_messages_sync(
                &user,
                &conversation_id,
                limit,
                before_seq,
                after_seq,
            )
        })
        .await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn send_client_message(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<SendMessageRequest>, JsonRejection>,
) -> Response {
    let result: Result<MessageView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let sender_user_id = user.user_id.clone();
        let app = user.app.clone();
        let message = spawn_cloud(move || {
            service.send_message_sync(
                &app,
                &conversation_id,
                "user",
                Some(&sender_user_id),
                &request,
            )
        })
        .await?;
        Ok(message)
    }
    .await;
    finish_created(&ctx, result)
}

async fn edit_message(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<axum::Json<EditMessageRequest>, JsonRejection>,
) -> Response {
    let result: Result<MessageView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path((conversation_id, message_id)) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let message = spawn_cloud(move || {
            service.edit_message_sync(&user, &conversation_id, &message_id, &request)
        })
        .await?;
        Ok(message)
    }
    .await;
    finish_item(&ctx, result)
}

async fn recall_message(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: Result<MessageView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path((conversation_id, message_id)) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let message = spawn_cloud(move || {
            service.recall_message_sync(&user, &conversation_id, &message_id)
        })
        .await?;
        Ok(message)
    }
    .await;
    finish_api_json(
        &ctx,
        result
            .map(|message| {
                CommandResponse::accepted(Some(message.message_id), "recalled")
            })
            .map_err(problem),
    )
}

async fn mark_read(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<MarkReadRequest>, JsonRejection>,
) -> Response {
    let result: Result<CommandResponse, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let cursor =
            spawn_cloud(move || service.mark_read_sync(&user, &conversation_id, &request)).await?;
        Ok(CommandResponse::accepted(
            Some(cursor.conversation_id),
            "read",
        ))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn list_members(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Response {
    let result: Result<CursorPage<ConversationMemberView>, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page = spawn_cloud(move || {
            service.list_members_sync(&user, &conversation_id, limit, query.cursor.as_deref())
        })
        .await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn add_members(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<AddMembersRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let conversation = spawn_cloud(move || {
            service.add_members_sync(&user, &conversation_id, &request)
        })
        .await?;
        Ok(conversation)
    }
    .await;
    finish_created(&ctx, result)
}

async fn remove_member(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path((conversation_id, target_user_id)) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let conversation = spawn_cloud(move || {
            service.remove_member_sync(&user, &conversation_id, &target_user_id)
        })
        .await?;
        Ok(conversation)
    }
    .await;
    finish_deleted(&ctx, result)
}

async fn update_member(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<axum::Json<UpdateMemberRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationMemberView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path((conversation_id, target_user_id)) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let member = spawn_cloud(move || {
            service.update_member_sync(&user, &conversation_id, &target_user_id, &request)
        })
        .await?;
        Ok(member)
    }
    .await;
    finish_item(&ctx, result)
}

async fn leave_conversation(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<CommandResponse, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let target = conversation_id.clone();
        spawn_cloud(move || service.leave_conversation_sync(&user, &target)).await?;
        Ok(CommandResponse::accepted(
            Some(conversation_id),
            "left",
        ))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn dissolve_conversation(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<CommandResponse, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let target = conversation_id.clone();
        spawn_cloud(move || service.dissolve_conversation_sync(&user, &target)).await?;
        Ok(CommandResponse::accepted(
            Some(conversation_id),
            "dissolved",
        ))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn transfer_owner(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<TransferOwnerRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let conversation = spawn_cloud(move || {
            service.transfer_owner_sync(&user, &conversation_id, &request)
        })
        .await?;
        Ok(conversation)
    }
    .await;
    finish_api_json(
        &ctx,
        result
            .map(|conversation| {
                CommandResponse::accepted(
                    Some(conversation.conversation_id),
                    "transferred",
                )
            })
            .map_err(problem),
    )
}

async fn set_preferences(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
    payload: Result<axum::Json<ConversationPreferencesRequest>, JsonRejection>,
) -> Response {
    let result: Result<ConversationPreferencesView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(conversation_id) = path.map_err(|_| invalid_path())?;
        let axum::Json(request) = payload.map_err(|_| invalid_body())?;
        let service = service.clone();
        let preferences = spawn_cloud(move || {
            service.set_conversation_preferences_sync(&user, &conversation_id, &request)
        })
        .await?;
        Ok(preferences)
    }
    .await;
    finish_item(&ctx, result)
}

async fn list_sync_events(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<SyncQuery>, QueryRejection>,
) -> Response {
    let result: Result<SyncEventPageView, CloudError> = async {
        let user = client_user(&ctx)?;
        let Query(query) = query.map_err(|_| invalid_query())?;
        let since = parse_optional_seq(query.since.as_deref(), "since")?.unwrap_or(0);
        let service = service.clone();
        let limit = query.limit.unwrap_or(0);
        let page =
            spawn_cloud(move || service.list_sync_events_sync(&user, since, limit)).await?;
        Ok(page)
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn list_devices(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
) -> Response {
    let result: Result<CursorPage<DeviceView>, CloudError> = async {
        let user = client_user(&ctx)?;
        let service = service.clone();
        let devices = spawn_cloud(move || service.list_devices_sync(&user)).await?;
        Ok(CursorPage {
            items: devices,
            page_info: PageInfo::complete(),
        })
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn revoke_device(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<Value, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(device_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let revoked = device_id.clone();
        spawn_cloud(move || service.revoke_device_sync(&user, &device_id)).await?;
        Ok(json!({"deviceId": revoked, "revoked": true}))
    }
    .await;
    finish_deleted(&ctx, result)
}

async fn revoke_session(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let result: Result<CommandResponse, CloudError> = async {
        let user = client_user(&ctx)?;
        let Path(session_id) = path.map_err(|_| invalid_path())?;
        let service = service.clone();
        let revoked = session_id.clone();
        spawn_cloud(move || service.revoke_session_sync(&user, &session_id)).await?;
        Ok(CommandResponse::accepted(Some(revoked), "revoked"))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}

async fn logout(
    State(service): State<CloudService>,
    Extension(ctx): Extension<WebRequestContext>,
) -> Response {
    let result: Result<CommandResponse, CloudError> = async {
        let user = client_user(&ctx)?;
        let session_id = current_session_id(&ctx)?;
        let service = service.clone();
        spawn_cloud(move || service.revoke_session_sync(&user, &session_id)).await?;
        Ok(CommandResponse::accepted(None, "logged_out"))
    }
    .await;
    finish_api_json(&ctx, result.map_err(problem))
}
