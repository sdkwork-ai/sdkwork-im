//! IM Cloud Open API route inventory and auth profiles.
//!
//! Every route uses the open-api flexible profile so the framework resolves
//! either an `X-API-Key` application server key or an `Authorization: Bearer`
//! application user token through the IM Cloud credential resolver. Handler
//! level checks separate the server surface from the client surface.

use sdkwork_web_contract::{HttpMethod, HttpRoute};
use sdkwork_web_core::HttpRouteManifest;

use crate::paths;

pub const API_SURFACE: &str = "open-api";

const fn route(
    method: HttpMethod,
    path: &'static str,
    operation_id: &'static str,
) -> HttpRoute {
    HttpRoute::api_key_or_dual_token(method, path, "cloud", operation_id)
}

pub const ROUTES: &[HttpRoute] = &[
    // Server API: application server key.
    route(HttpMethod::Get, paths::USERS, "cloudUsers.list"),
    route(HttpMethod::Post, paths::USERS, "cloudUsers.create"),
    route(HttpMethod::Get, paths::USER, "cloudUsers.retrieve"),
    route(HttpMethod::Patch, paths::USER, "cloudUsers.update"),
    route(
        HttpMethod::Post,
        paths::USER_TOKENS,
        "cloudUsers.tokens.create",
    ),
    route(
        HttpMethod::Get,
        paths::CONVERSATION,
        "cloudConversations.retrieve",
    ),
    route(
        HttpMethod::Get,
        paths::CONVERSATION_MESSAGES,
        "cloudMessages.list",
    ),
    route(
        HttpMethod::Post,
        paths::CONVERSATION_MESSAGES,
        "cloudMessages.create",
    ),
    route(
        HttpMethod::Post,
        paths::CONVERSATION_GROUPS,
        "cloudGroups.create",
    ),
    route(HttpMethod::Get, paths::GAME_ROOMS, "cloudGameRooms.list"),
    route(
        HttpMethod::Post,
        paths::GAME_ROOMS,
        "cloudGameRooms.create",
    ),
    route(
        HttpMethod::Get,
        paths::GAME_ROOM,
        "cloudGameRooms.retrieve",
    ),
    route(
        HttpMethod::Patch,
        paths::GAME_ROOM,
        "cloudGameRooms.update",
    ),
    route(
        HttpMethod::Delete,
        paths::GAME_ROOM,
        "cloudGameRooms.dissolve",
    ),
    route(HttpMethod::Get, paths::USAGE, "cloudUsage.retrieve"),
    // Client API: application user token.
    route(HttpMethod::Get, paths::CLIENT_ME, "cloudClient.me.retrieve"),
    route(
        HttpMethod::Post,
        paths::CLIENT_DIRECT_CONVERSATION,
        "cloudClient.directConversations.create",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_GROUP_CONVERSATION,
        "cloudClient.groupConversations.create",
    ),
    route(
        HttpMethod::Get,
        paths::CLIENT_CONVERSATIONS,
        "cloudClient.conversations.list",
    ),
    route(
        HttpMethod::Get,
        paths::CLIENT_CONVERSATION,
        "cloudClient.conversations.retrieve",
    ),
    route(
        HttpMethod::Patch,
        paths::CLIENT_CONVERSATION,
        "cloudClient.conversations.update",
    ),
    route(
        HttpMethod::Get,
        paths::CLIENT_CONVERSATION_MESSAGES,
        "cloudClient.messages.list",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_CONVERSATION_MESSAGES,
        "cloudClient.messages.create",
    ),
    route(
        HttpMethod::Patch,
        paths::CLIENT_CONVERSATION_MESSAGE,
        "cloudClient.messages.update",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_MESSAGE_RECALL,
        "cloudClient.messages.recall",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_CONVERSATION_READ,
        "cloudClient.conversations.read",
    ),
    route(
        HttpMethod::Get,
        paths::CLIENT_CONVERSATION_MEMBERS,
        "cloudClient.members.list",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_CONVERSATION_MEMBERS,
        "cloudClient.members.create",
    ),
    route(
        HttpMethod::Delete,
        paths::CLIENT_CONVERSATION_MEMBER,
        "cloudClient.members.delete",
    ),
    route(
        HttpMethod::Patch,
        paths::CLIENT_CONVERSATION_MEMBER,
        "cloudClient.members.update",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_CONVERSATION_LEAVE,
        "cloudClient.conversations.leave",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_CONVERSATION_DISSOLVE,
        "cloudClient.conversations.dissolve",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_CONVERSATION_TRANSFER,
        "cloudClient.conversations.transfer",
    ),
    route(
        HttpMethod::Put,
        paths::CLIENT_CONVERSATION_PREFERENCES,
        "cloudClient.conversations.preferences.update",
    ),
    route(
        HttpMethod::Get,
        paths::CLIENT_SYNC,
        "cloudClient.sync.list",
    ),
    route(
        HttpMethod::Get,
        paths::CLIENT_DEVICES,
        "cloudClient.meDevices.list",
    ),
    route(
        HttpMethod::Delete,
        paths::CLIENT_DEVICE,
        "cloudClient.meDevices.delete",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_SESSION_REVOKE,
        "cloudClient.sessions.revoke",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_LOGOUT,
        "cloudClient.logout",
    ),
    route(
        HttpMethod::Get,
        paths::CLIENT_GAME_ROOMS,
        "cloudClient.gameRooms.list",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_GAME_ROOM_JOIN,
        "cloudClient.gameRooms.join",
    ),
    route(
        HttpMethod::Post,
        paths::CLIENT_GAME_ROOM_LEAVE,
        "cloudClient.gameRooms.leave",
    ),
];

pub fn route_manifest() -> HttpRouteManifest {
    HttpRouteManifest::new(ROUTES)
}
