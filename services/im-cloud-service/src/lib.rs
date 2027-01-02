//! IM Cloud core service: application-scoped, multi-tenant instant messaging.
//!
//! One IM Cloud instance serves many tenants. Inside a tenant/organization
//! scope, every application owns its users, devices, conversations, messages,
//! read cursors, sync events, usage, and audit records. All public methods take
//! an explicit scope resolved from a verified credential; there is no ambient
//! fallback and no cross-application default.

mod application;
mod db;
mod error;
mod identity;
mod messaging;
mod metering;
mod model;

pub use db::{
    CloudConnectionManager, CloudPgConnection, CloudPgPool, CloudService, http_status_for,
    spawn_cloud,
};
pub use error::{CloudError, CloudErrorKind};
pub use model::{
    AddMembersRequest, AdminScope, AppScope, AppUserView, ApplicationView,
    ConversationCursor, ConversationMemberView, ConversationPageView, CursorPage,
    ConversationPreferencesRequest, ConversationPreferencesView, ConversationView,
    CreateApplicationRequest, CreateCredentialRequest, CreateDirectConversationRequest,
    CreateGameRoomRequest, CreateGroupConversationRequest, CreateUserRequest,
    CredentialSecretView, CredentialView,
    EditMessageRequest,
    DeviceView, EnvironmentView, GameRoomPageView, GameRoomView, IdCursor, IssueTokenRequest,
    MarkReadRequest,
    MessagePageView, MessageView, PageInfo, SendMessageRequest, SyncEventPageView,
    SyncEventView, TokenPayload, TokenView, TransferOwnerRequest, UpdateApplicationRequest,
    UpdateConversationRequest, UpdateGameRoomRequest, UpdateMemberRequest, UpdateUserRequest,
    UsageMetricView, UsageSummaryView, UserScope, VerifiedServerCredential,
    VerifiedUserSession,
};
