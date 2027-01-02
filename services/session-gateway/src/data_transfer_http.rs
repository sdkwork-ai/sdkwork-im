use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use im_app_context::AppContext;
use sdkwork_im_data_transfer::error::DataTransferError;
use sdkwork_im_data_transfer::model::{DataCaller, DataMemberRole};
use sdkwork_web_core::{ProblemCorrelation, WebFrameworkError, problem_response};
use sdkwork_im_data_transfer::wire::{
    AckDataHttpRequest, AddMemberHttpRequest, CreateChannelHttpRequest, DataAckView,
    DataChannelListData, DataChannelView, DataMemberListData,
    DataMemberView, DataMessageListData, DataPageInfoView, DataPublishResultView,
    DataTransferStatsView, PublishDataHttpRequest, UpdateChannelHttpRequest,
    decode_message_cursor,
};
use sdkwork_utils_rust::http_api::{
    SDKWORK_TRACE_ID_HEADER, SdkWorkApiResponse,
};
use serde::Deserialize;

use crate::api_error::{ApiError, api_error_kind};
use crate::{AppState, resolve_request_app_context};

/// Error type for the publish endpoint so a rate-limited response carries the
/// standard `Retry-After` hint derived from the data runtime token bucket.
pub(crate) enum PublishHttpError {
    Api(ApiError),
    Data(DataTransferError),
}

impl From<ApiError> for PublishHttpError {
    fn from(value: ApiError) -> Self {
        Self::Api(value)
    }
}

impl From<DataTransferError> for PublishHttpError {
    fn from(value: DataTransferError) -> Self {
        Self::Data(value)
    }
}

impl IntoResponse for PublishHttpError {
    fn into_response(self) -> Response {
        match self {
            Self::Api(error) => error.into_response(),
            Self::Data(error) => {
                let retry_after_seconds = error
                    .retry_after_ms()
                    .map(|ms| ms.div_ceil(1000).max(1));
                let api_error: ApiError = error.into();
                let framework_error = WebFrameworkError {
                    kind: api_error_kind(&api_error.status),
                    message: api_error.message,
                    retry_after_seconds,
                    auth_profile: None,
                    failed_stage: None,
                    reason: None,
                };
                problem_response(&framework_error, ProblemCorrelation::from(None))
            }
        }
    }
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct DataListQuery {
    pub cursor: Option<String>,
    pub page_size: Option<u32>,
}

fn resolve_trace_id(headers: &HeaderMap) -> String {
    headers
        .get(SDKWORK_TRACE_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .unwrap_or_else(|| format!("data-{}", chrono::Utc::now().timestamp_millis()))
}

fn caller_from_auth(auth: &AppContext) -> DataCaller {
    let mut caller = DataCaller::new(
        auth.tenant_id.clone(),
        auth.organization_id.clone(),
        auth.actor_id.clone(),
        auth.actor_kind.clone(),
    );
    if let Some(device_id) = auth.device_id.as_deref() {
        caller = caller.with_device(device_id);
    }
    if let Some(session_id) = auth.session_id.as_deref() {
        caller = caller.with_session(session_id);
    }
    caller
}

fn item_response<T: serde::Serialize>(
    data: T,
    trace_id: String,
) -> Json<SdkWorkApiResponse<serde_json::Value>> {
    Json(SdkWorkApiResponse::success(
        serde_json::json!({ "item": data }),
        trace_id,
    ))
}

pub(crate) async fn create_data_channel(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Json(request): Json<CreateChannelHttpRequest>,
) -> Result<(StatusCode, Json<SdkWorkApiResponse<serde_json::Value>>), ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let outcome = state
        .data_transfer
        .create_channel(&caller, request.into_domain()?)?;
    Ok((
        StatusCode::CREATED,
        item_response(
            DataChannelView::from_channel(&outcome.channel),
            resolve_trace_id(&headers),
        ),
    ))
}

pub(crate) async fn list_data_channels(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Query(query): Query<DataListQuery>,
) -> Result<Json<SdkWorkApiResponse<serde_json::Value>>, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let page_size = match query.page_size {
        Some(value) => usize::try_from(value).map_err(|_| {
            ApiError::bad_request("page_size_invalid", "page_size must be a positive integer")
        })?,
        None => 20,
    };
    let outcome = state.data_transfer.list_channels(
        &caller,
        query.cursor.as_deref(),
        Some(page_size),
    )?;
    let data = DataChannelListData {
        items: outcome
            .items
            .iter()
            .map(DataChannelView::from_channel)
            .collect(),
        page_info: DataPageInfoView {
            mode: "cursor".into(),
            next_cursor: outcome.next_cursor,
            has_more: outcome.has_more,
        },
    };
    Ok(Json(SdkWorkApiResponse::success(
        serde_json::to_value(data).map_err(|error| {
            ApiError::internal("data_response_serialize_failed", error.to_string())
        })?,
        resolve_trace_id(&headers),
    )))
}

pub(crate) async fn get_data_channel(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
) -> Result<Json<SdkWorkApiResponse<serde_json::Value>>, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let channel = state
        .data_transfer
        .get_channel(&caller, channel_id.as_str())?;
    Ok(item_response(
        DataChannelView::from_channel(&channel),
        resolve_trace_id(&headers),
    ))
}

pub(crate) async fn update_data_channel(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
    Json(request): Json<UpdateChannelHttpRequest>,
) -> Result<Json<SdkWorkApiResponse<serde_json::Value>>, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let channel = state.data_transfer.update_channel(
        &caller,
        channel_id.as_str(),
        request.into_domain()?,
    )?;
    Ok(item_response(
        DataChannelView::from_channel(&channel),
        resolve_trace_id(&headers),
    ))
}

pub(crate) async fn delete_data_channel(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    state
        .data_transfer
        .delete_channel(&caller, channel_id.as_str())?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn add_data_member(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
    Json(request): Json<AddMemberHttpRequest>,
) -> Result<(StatusCode, Json<SdkWorkApiResponse<serde_json::Value>>), ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let role = match request.role.as_deref() {
        Some(value) => Some(DataMemberRole::parse(value)?),
        None => None,
    };
    let principal_kind = request.principal_kind.unwrap_or_else(|| "user".into());
    let member = state.data_transfer.add_member(
        &caller,
        channel_id.as_str(),
        request.principal_id.as_str(),
        principal_kind.as_str(),
        role,
    )?;
    Ok((
        StatusCode::CREATED,
        item_response(
            DataMemberView {
                channel_id: member.channel_id,
                principal_id: member.principal_id,
                principal_kind: member.principal_kind,
                role: member.role,
                joined_at_ms: member.joined_at_ms,
            },
            resolve_trace_id(&headers),
        ),
    ))
}

pub(crate) async fn list_data_members(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
    Query(query): Query<DataListQuery>,
) -> Result<Json<SdkWorkApiResponse<serde_json::Value>>, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let page_size = match query.page_size {
        Some(value) => usize::try_from(value).map_err(|_| {
            ApiError::bad_request("page_size_invalid", "page_size must be a positive integer")
        })?,
        None => 20,
    };
    let outcome = state.data_transfer.list_members(
        &caller,
        channel_id.as_str(),
        query.cursor.as_deref(),
        Some(page_size),
    )?;
    let data = DataMemberListData {
        items: outcome.items.into_iter().map(DataMemberView::from).collect(),
        page_info: DataPageInfoView {
            mode: "cursor".into(),
            next_cursor: outcome.next_cursor,
            has_more: outcome.has_more,
        },
    };
    Ok(Json(SdkWorkApiResponse::success(
        serde_json::to_value(data).map_err(|error| {
            ApiError::internal("data_response_serialize_failed", error.to_string())
        })?,
        resolve_trace_id(&headers),
    )))
}

pub(crate) async fn remove_data_member(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path((channel_id, principal_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    state.data_transfer.remove_member(
        &caller,
        channel_id.as_str(),
        principal_id.as_str(),
    )?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn publish_data_message(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
    Json(request): Json<PublishDataHttpRequest>,
) -> Result<(StatusCode, Json<SdkWorkApiResponse<serde_json::Value>>), PublishHttpError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let outcome = state.data_transfer.publish(
        &caller,
        channel_id.as_str(),
        request.into_domain()?,
    )?;
    Ok((
        StatusCode::CREATED,
        item_response(
            DataPublishResultView::new(&outcome),
            resolve_trace_id(&headers),
        ),
    ))
}

pub(crate) async fn list_data_messages(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
    Query(query): Query<DataListQuery>,
) -> Result<Json<SdkWorkApiResponse<serde_json::Value>>, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let after_seq = match query.cursor.as_deref() {
        Some(cursor) if !cursor.trim().is_empty() => Some(decode_message_cursor(cursor)?),
        _ => None,
    };
    let limit = match query.page_size {
        Some(value) => Some(
            usize::try_from(value).map_err(|_| {
                ApiError::bad_request(
                    "page_size_invalid",
                    "page_size must be a positive integer",
                )
            })?,
        ),
        None => None,
    };
    let outcome = state.data_transfer.pull_messages(
        &caller,
        channel_id.as_str(),
        after_seq,
        limit,
    )?;
    let data = DataMessageListData::new(outcome);
    Ok(Json(SdkWorkApiResponse::success(
        serde_json::to_value(data).map_err(|error| {
            ApiError::internal("data_response_serialize_failed", error.to_string())
        })?,
        resolve_trace_id(&headers),
    )))
}

pub(crate) async fn ack_data_messages(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
    Path(channel_id): Path<String>,
    Json(request): Json<AckDataHttpRequest>,
) -> Result<Json<SdkWorkApiResponse<serde_json::Value>>, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let (acked_seq, trimmed_through_seq) =
        state
            .data_transfer
            .ack(&caller, channel_id.as_str(), request.acked_seq)?;
    Ok(item_response(
        DataAckView {
            channel_id,
            acked_seq,
            trimmed_through_seq,
        },
        resolve_trace_id(&headers),
    ))
}

pub(crate) async fn get_data_stats(
    auth: Option<Extension<AppContext>>,
    headers: HeaderMap,
    State(state): State<AppState>,
) -> Result<Json<SdkWorkApiResponse<serde_json::Value>>, ApiError> {
    let auth = resolve_request_app_context(auth, &headers, &state.auth_resolver).await?;
    let caller = caller_from_auth(&auth);
    let stats = state.data_transfer.stats_for_caller(&caller)?;
    Ok(item_response(
        DataTransferStatsView::from(stats),
        resolve_trace_id(&headers),
    ))
}

