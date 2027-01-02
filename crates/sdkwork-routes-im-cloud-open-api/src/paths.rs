//! Canonical IM Cloud Open API paths (`/im/v3/api/cloud`).

/// Mount root of the IM Cloud Open API surface.
pub const PREFIX: &str = "/im/v3/api/cloud";

// Server API (application server key).
pub const USERS: &str = "/im/v3/api/cloud/users";
pub const USER: &str = "/im/v3/api/cloud/users/{userId}";
pub const USER_TOKENS: &str = "/im/v3/api/cloud/users/{userId}/tokens";
pub const CONVERSATION: &str = "/im/v3/api/cloud/conversations/{conversationId}";
pub const CONVERSATION_MESSAGES: &str =
    "/im/v3/api/cloud/conversations/{conversationId}/messages";
pub const CONVERSATION_GROUPS: &str = "/im/v3/api/cloud/conversations/groups";
pub const GAME_ROOMS: &str = "/im/v3/api/cloud/game_rooms";
pub const GAME_ROOM: &str = "/im/v3/api/cloud/game_rooms/{roomId}";
pub const USAGE: &str = "/im/v3/api/cloud/usage";

// Client API (application user token).
pub const CLIENT_ME: &str = "/im/v3/api/cloud/client/me";
pub const CLIENT_CONVERSATIONS: &str = "/im/v3/api/cloud/client/conversations";
pub const CLIENT_DIRECT_CONVERSATION: &str = "/im/v3/api/cloud/client/conversations/direct";
pub const CLIENT_GROUP_CONVERSATION: &str = "/im/v3/api/cloud/client/conversations/groups";
pub const CLIENT_CONVERSATION: &str = "/im/v3/api/cloud/client/conversations/{conversationId}";
pub const CLIENT_CONVERSATION_MESSAGES: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/messages";
pub const CLIENT_CONVERSATION_MESSAGE: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}";
pub const CLIENT_MESSAGE_RECALL: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/messages/{messageId}/recall";
pub const CLIENT_CONVERSATION_READ: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/read";
pub const CLIENT_CONVERSATION_MEMBERS: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/members";
pub const CLIENT_CONVERSATION_MEMBER: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/members/{userId}";
pub const CLIENT_CONVERSATION_LEAVE: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/leave";
pub const CLIENT_CONVERSATION_DISSOLVE: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/dissolve";
pub const CLIENT_CONVERSATION_TRANSFER: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/transfer";
pub const CLIENT_CONVERSATION_PREFERENCES: &str =
    "/im/v3/api/cloud/client/conversations/{conversationId}/preferences";
pub const CLIENT_SYNC: &str = "/im/v3/api/cloud/client/sync";
pub const CLIENT_DEVICES: &str = "/im/v3/api/cloud/client/me/devices";
pub const CLIENT_DEVICE: &str = "/im/v3/api/cloud/client/me/devices/{deviceId}";
pub const CLIENT_SESSION_REVOKE: &str = "/im/v3/api/cloud/client/sessions/{sessionId}/revoke";
pub const CLIENT_LOGOUT: &str = "/im/v3/api/cloud/client/logout";
pub const CLIENT_GAME_ROOMS: &str = "/im/v3/api/cloud/client/game_rooms";
pub const CLIENT_GAME_ROOM_JOIN: &str = "/im/v3/api/cloud/client/game_rooms/{roomId}/join";
pub const CLIENT_GAME_ROOM_LEAVE: &str = "/im/v3/api/cloud/client/game_rooms/{roomId}/leave";
