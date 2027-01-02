//! Public IM Cloud data-transfer objects and command requests.
//!
//! Every identifier is an opaque string. 64-bit wire integers (sequences,
//! quantities, unread counts) are decimal strings per API_SPEC section 13.6.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Management scope resolved from the verified SDKWork IAM credential.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminScope {
    pub tenant_id: String,
    pub organization_id: String,
}

impl AdminScope {
    pub fn new(tenant_id: impl Into<String>, organization_id: impl Into<String>) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            organization_id: organization_id.into(),
        }
    }
}

/// Application/environment data-plane scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppScope {
    pub tenant_id: String,
    pub organization_id: String,
    pub application_id: String,
    pub environment: String,
}

impl AppScope {
    pub fn new(
        tenant_id: impl Into<String>,
        organization_id: impl Into<String>,
        application_id: impl Into<String>,
        environment: impl Into<String>,
    ) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            organization_id: organization_id.into(),
            application_id: application_id.into(),
            environment: environment.into(),
        }
    }

    pub fn admin(&self) -> AdminScope {
        AdminScope {
            tenant_id: self.tenant_id.clone(),
            organization_id: self.organization_id.clone(),
        }
    }
}

/// Application/environment/user scope of an authenticated communication user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserScope {
    pub app: AppScope,
    pub user_id: String,
}

/// Cursor pagination metadata shared by every IM Cloud list operation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub mode: String,
    pub has_more: bool,
    pub next_cursor: Option<String>,
}

impl PageInfo {
    pub fn cursor(has_more: bool, next_cursor: Option<String>) -> Self {
        Self {
            mode: "cursor".to_owned(),
            has_more,
            next_cursor,
        }
    }

    /// A complete, non-paginated page (bounded nested collections such as an
    /// application's three environments).
    pub fn complete() -> Self {
        Self::cursor(false, None)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CursorPage<T> {
    pub items: Vec<T>,
    pub page_info: PageInfo,
}

pub type ConversationPageView = CursorPage<ConversationView>;
pub type SyncEventPageView = CursorPage<SyncEventView>;

impl UserScope {
    pub fn new(app: AppScope, user_id: impl Into<String>) -> Self {
        Self {
            app,
            user_id: user_id.into(),
        }
    }
}

/// The supported application environments. `production` is the canonical wire
/// value; the PRD shorthand "prod" is never persisted.
pub const CLOUD_ENVIRONMENTS: [&str; 3] = ["development", "test", "production"];

pub fn is_cloud_environment(value: &str) -> bool {
    CLOUD_ENVIRONMENTS.contains(&value)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentView {
    pub environment: String,
    pub status: String,
    pub settings: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationView {
    pub application_id: String,
    pub app_key: String,
    pub name: String,
    pub description: String,
    pub icon_url: Option<String>,
    pub app_type: String,
    pub status: String,
    pub environments: Vec<EnvironmentView>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub disabled_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateApplicationRequest {
    pub app_key: String,
    pub name: String,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub app_type: Option<String>,
    pub settings: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateApplicationRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub icon_url: Option<String>,
    pub app_type: Option<String>,
    /// `active` or `disabled`.
    pub status: Option<String>,
    pub settings: Option<Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CredentialView {
    pub credential_id: String,
    pub application_id: String,
    pub environment: String,
    pub kind: String,
    pub name: String,
    pub secret_prefix: String,
    pub scopes: Vec<String>,
    pub status: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

/// Credential plus the one-time plaintext secret. The plaintext is never
/// returned by list/get/rotate-after-the-fact operations.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CredentialSecretView {
    pub credential: CredentialView,
    pub secret: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateCredentialRequest {
    /// `client` or `server`.
    pub kind: String,
    pub name: Option<String>,
    pub scopes: Option<Vec<String>>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppUserView {
    pub user_id: String,
    pub nickname: String,
    pub avatar_url: Option<String>,
    pub gender: String,
    pub profile: Value,
    pub custom_fields: Value,
    pub tags: Vec<String>,
    pub status: String,
    pub platform_user_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_active_at: Option<DateTime<Utc>>,
    pub deactivated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub user_id: String,
    pub nickname: Option<String>,
    pub avatar_url: Option<String>,
    pub gender: Option<String>,
    pub profile: Option<Value>,
    pub custom_fields: Option<Value>,
    pub tags: Option<Vec<String>>,
    pub platform_user_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserRequest {
    pub nickname: Option<String>,
    pub avatar_url: Option<String>,
    pub gender: Option<String>,
    pub profile: Option<Value>,
    pub custom_fields: Option<Value>,
    pub tags: Option<Vec<String>>,
    /// `active`, `disabled` or `deactivated`.
    pub status: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct IssueTokenRequest {
    pub device_id: Option<String>,
    pub device_name: Option<String>,
    pub device_type: Option<String>,
    pub os_version: Option<String>,
    pub client_version: Option<String>,
    #[serde(default, with = "sdkwork_utils_rust::serde_int64::option")]
    pub expires_in_seconds: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TokenView {
    pub user_id: String,
    pub session_id: String,
    pub device_id: String,
    pub token: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceView {
    pub device_id: String,
    pub user_id: String,
    pub device_name: String,
    pub device_type: String,
    pub os_version: String,
    pub client_version: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub last_active_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationView {
    pub conversation_id: String,
    pub conversation_type: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub announcement: String,
    pub owner_user_id: Option<String>,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub member_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub max_members: i64,
    pub status: String,
    pub peer_user_id: Option<String>,
    pub last_message_id: Option<String>,
    /// Decimal string of the 64-bit sequence.
    pub last_message_seq: String,
    pub last_message_at: Option<DateTime<Utc>>,
    pub last_message_summary: Option<String>,
    /// Decimal string of the unread count for the requesting user.
    pub unread_count: String,
    pub pinned: bool,
    pub muted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateDirectConversationRequest {
    pub peer_user_id: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateGroupConversationRequest {
    pub name: String,
    pub member_user_ids: Vec<String>,
    #[serde(default, with = "sdkwork_utils_rust::serde_int64::option")]
    pub max_members: Option<i64>,
    pub avatar_url: Option<String>,
    /// Server-side creation can choose the owner; client creation always uses
    /// the caller as owner and rejects a different value.
    pub owner_user_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateConversationRequest {
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    pub announcement: Option<String>,
}

/// Tenant/application scoped game room backed by an IM Cloud group
/// conversation with a reserved `sdkwork.gameRoom` settings payload.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GameRoomView {
    pub room_id: String,
    pub conversation_id: String,
    pub game_id: String,
    pub name: String,
    pub owner_user_id: Option<String>,
    pub status: String,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub member_count: i64,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub max_members: i64,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub dissolved_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CreateGameRoomRequest {
    pub game_id: String,
    pub name: String,
    pub owner_user_id: String,
    pub member_user_ids: Vec<String>,
    #[serde(default, with = "sdkwork_utils_rust::serde_int64::option")]
    pub max_members: Option<i64>,
    pub metadata: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateGameRoomRequest {
    pub name: Option<String>,
    #[serde(default, with = "sdkwork_utils_rust::serde_int64::option")]
    pub max_members: Option<i64>,
    pub metadata: Option<Value>,
}

pub type GameRoomPageView = CursorPage<GameRoomView>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationMemberView {
    pub conversation_id: String,
    pub user_id: String,
    pub role: String,
    pub state: String,
    pub nickname: Option<String>,
    pub muted_until: Option<DateTime<Utc>>,
    pub joined_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMemberRequest {
    /// `admin` or `member`; ownership changes use the transfer endpoint.
    pub role: Option<String>,
    pub nickname: Option<String>,
    pub muted_until: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AddMembersRequest {
    pub user_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TransferOwnerRequest {
    pub new_owner_user_id: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPreferencesRequest {
    pub pinned: Option<bool>,
    pub muted: Option<bool>,
    pub hidden: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationPreferencesView {
    pub conversation_id: String,
    pub pinned: bool,
    pub muted: bool,
    pub hidden: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MessageView {
    pub conversation_id: String,
    pub message_id: String,
    /// Decimal string of the 64-bit per-conversation sequence.
    pub message_seq: String,
    pub sender_kind: String,
    pub sender_user_id: String,
    pub client_msg_id: Option<String>,
    pub message_type: String,
    pub payload: Value,
    pub reply_to_message_id: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub edited_at: Option<DateTime<Utc>>,
    pub recalled_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageRequest {
    pub message_type: String,
    pub payload: Option<Value>,
    pub client_msg_id: Option<String>,
    pub reply_to_message_id: Option<String>,
    /// Server-side send only: send as this application user instead of system.
    pub sender_user_id: Option<String>,
    /// Client send only: target conversation.
    pub conversation_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EditMessageRequest {
    /// Editing changes content only; when supplied it must equal the current
    /// message type.
    pub message_type: Option<String>,
    pub payload: Option<Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MessagePageView {
    pub items: Vec<MessageView>,
    /// `nextCursor` is the cursor to pass as `beforeSeq` for older messages
    /// (or as `afterSeq` when the page was requested with `afterSeq`).
    pub page_info: PageInfo,
    /// Cursor to pass as `afterSeq` for newer messages.
    #[serde(skip_serializing)]
    pub next_after_seq: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MarkReadRequest {
    /// Decimal string of the 64-bit sequence the user has read up to.
    pub read_seq: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReadCursorView {
    pub conversation_id: String,
    pub user_id: String,
    pub read_seq: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SyncEventView {
    pub event_seq: String,
    pub event_type: String,
    pub conversation_id: Option<String>,
    pub message_id: Option<String>,
    pub payload: Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UsageMetricView {
    pub metric: String,
    pub quantity: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UsageSummaryView {
    pub period: String,
    pub metrics: Vec<UsageMetricView>,
}

/// Verified application server credential.
#[derive(Clone, Debug)]
pub struct VerifiedServerCredential {
    pub scope: AppScope,
    pub credential_id: String,
    pub scopes: Vec<String>,
}

/// Verified application user token plus session/device identity.
#[derive(Clone, Debug)]
pub struct VerifiedUserSession {
    pub scope: UserScope,
    pub session_id: String,
    pub device_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TokenPayload {
    pub v: u8,
    pub sid: String,
    pub uid: String,
    pub aid: String,
    pub tid: String,
    pub oid: String,
    pub env: String,
    pub exp: i64,
}

/// A list cursor for applications/users, encoded as base64url JSON.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IdCursor {
    pub id: String,
}

/// A conversation inbox cursor, ordering by `last_message_at DESC NULLS LAST`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConversationCursor {
    pub at: Option<DateTime<Utc>>,
    pub id: String,
}
