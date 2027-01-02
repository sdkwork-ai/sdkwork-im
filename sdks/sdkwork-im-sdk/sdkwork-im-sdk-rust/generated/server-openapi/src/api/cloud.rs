use std::sync::Arc;

use crate::api::paths::im_path;
use crate::api::paths::append_query_string;
use crate::http::{SdkworkError, SdkworkHttpClient};
use crate::models::{CloudAddMembersRequest, CloudConversation, CloudConversationPreferences, CloudConversationPreferencesRequest, CloudCreateDirectConversationRequest, CloudCreateGameRoomRequest, CloudCreateGroupConversationRequest, CloudCreateUserRequest, CloudEditMessageRequest, CloudGameRoom, CloudIssueTokenRequest, CloudMarkReadRequest, CloudMember, CloudMessage, CloudSendMessageRequest, CloudToken, CloudTransferOwnerRequest, CloudUpdateConversationRequest, CloudUpdateGameRoomRequest, CloudUpdateMemberRequest, CloudUpdateUserRequest, CloudUsageSummary, CloudUser};

#[derive(Clone)]
pub struct CloudApi {
    client: Arc<SdkworkHttpClient>,
}

impl CloudApi {
    pub fn new(client: Arc<SdkworkHttpClient>) -> Self {
        Self { client }
    }

    /// List application users
    pub async fn users_list(&self, page_size: Option<i64>, cursor: Option<&str>, status: Option<&str>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
            QueryParameterSpec::new("cursor", cursor, "form", true, false, None),
            QueryParameterSpec::new("status", status, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&"/cloud/users".to_string()), &query);
        self.client.get(&path, None, None).await
    }

    /// Create an application user
    pub async fn users_create(&self, body: &CloudCreateUserRequest) -> Result<CloudUser, SdkworkError> {
        let path = im_path(&"/cloud/users".to_string());
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Retrieve an application user
    pub async fn users_retrieve(&self, user_id: &str) -> Result<CloudUser, SdkworkError> {
        let path = im_path(&format!("/cloud/users/{}", serialize_path_parameter(user_id, PathParameterSpec::new("userId", "simple", false))));
        self.client.get(&path, None, None).await
    }

    /// Update an application user
    pub async fn users_update(&self, user_id: &str, body: &CloudUpdateUserRequest) -> Result<CloudUser, SdkworkError> {
        let path = im_path(&format!("/cloud/users/{}", serialize_path_parameter(user_id, PathParameterSpec::new("userId", "simple", false))));
        self.client.patch(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Issue an application user login token
    pub async fn users_tokens_create(&self, user_id: &str, body: &CloudIssueTokenRequest) -> Result<CloudToken, SdkworkError> {
        let path = im_path(&format!("/cloud/users/{}/tokens", serialize_path_parameter(user_id, PathParameterSpec::new("userId", "simple", false))));
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Retrieve an application conversation
    pub async fn conversations_retrieve(&self, conversation_id: &str) -> Result<CloudConversation, SdkworkError> {
        let path = im_path(&format!("/cloud/conversations/{}", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.get(&path, None, None).await
    }

    /// List application conversation messages
    pub async fn messages_list(&self, conversation_id: &str, page_size: Option<i64>, before_seq: Option<&str>, after_seq: Option<&str>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
            QueryParameterSpec::new("before_seq", before_seq, "form", true, false, None),
            QueryParameterSpec::new("after_seq", after_seq, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&format!("/cloud/conversations/{}/messages", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false)))), &query);
        self.client.get(&path, None, None).await
    }

    /// Send a message as the application or an application user
    pub async fn messages_create(&self, conversation_id: &str, body: &CloudSendMessageRequest) -> Result<CloudMessage, SdkworkError> {
        let path = im_path(&format!("/cloud/conversations/{}/messages", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Create an application group conversation
    pub async fn groups_create(&self, body: &CloudCreateGroupConversationRequest) -> Result<CloudConversation, SdkworkError> {
        let path = im_path(&"/cloud/conversations/groups".to_string());
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Retrieve application usage for a calendar month
    pub async fn usage_retrieve(&self, period: Option<&str>) -> Result<CloudUsageSummary, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("period", period, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&"/cloud/usage".to_string()), &query);
        self.client.get(&path, None, None).await
    }

    /// Retrieve the current application user
    pub async fn client_me_retrieve(&self) -> Result<CloudUser, SdkworkError> {
        let path = im_path(&"/cloud/client/me".to_string());
        self.client.get(&path, None, None).await
    }

    /// Create or reuse a direct conversation
    pub async fn client_direct_conversations_create(&self, body: &CloudCreateDirectConversationRequest) -> Result<CloudConversation, SdkworkError> {
        let path = im_path(&"/cloud/client/conversations/direct".to_string());
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Create a group conversation
    pub async fn client_group_conversations_create(&self, body: &CloudCreateGroupConversationRequest) -> Result<CloudConversation, SdkworkError> {
        let path = im_path(&"/cloud/client/conversations/groups".to_string());
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// List the current user inbox
    pub async fn client_conversations_list(&self, page_size: Option<i64>, cursor: Option<&str>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
            QueryParameterSpec::new("cursor", cursor, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&"/cloud/client/conversations".to_string()), &query);
        self.client.get(&path, None, None).await
    }

    /// Retrieve a conversation
    pub async fn client_conversations_retrieve(&self, conversation_id: &str) -> Result<CloudConversation, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.get(&path, None, None).await
    }

    /// Update group conversation metadata
    pub async fn client_conversations_update(&self, conversation_id: &str, body: &CloudUpdateConversationRequest) -> Result<CloudConversation, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.patch(&path, Some(body), None, None, Some("application/json")).await
    }

    /// List conversation history
    pub async fn client_messages_list(&self, conversation_id: &str, page_size: Option<i64>, before_seq: Option<&str>, after_seq: Option<&str>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
            QueryParameterSpec::new("before_seq", before_seq, "form", true, false, None),
            QueryParameterSpec::new("after_seq", after_seq, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&format!("/cloud/client/conversations/{}/messages", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false)))), &query);
        self.client.get(&path, None, None).await
    }

    /// Send a message as the current user
    pub async fn client_messages_create(&self, conversation_id: &str, body: &CloudSendMessageRequest) -> Result<CloudMessage, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/messages", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Edit a message sent by the current user
    pub async fn client_messages_update(&self, conversation_id: &str, message_id: &str, body: &CloudEditMessageRequest) -> Result<CloudMessage, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/messages/{}", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false)), serialize_path_parameter(message_id, PathParameterSpec::new("messageId", "simple", false))));
        self.client.patch(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Recall a message
    pub async fn client_messages_recall(&self, conversation_id: &str, message_id: &str) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/messages/{}/recall", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false)), serialize_path_parameter(message_id, PathParameterSpec::new("messageId", "simple", false))));
        self.client.post(&path, Option::<&serde_json::Value>::None, None, None, None).await
    }

    /// Mark a conversation read through a sequence
    pub async fn client_conversations_read(&self, conversation_id: &str, body: &CloudMarkReadRequest) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/read", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// List conversation members
    pub async fn client_members_list(&self, conversation_id: &str, page_size: Option<i64>, cursor: Option<&str>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
            QueryParameterSpec::new("cursor", cursor, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&format!("/cloud/client/conversations/{}/members", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false)))), &query);
        self.client.get(&path, None, None).await
    }

    /// Add group conversation members
    pub async fn client_members_create(&self, conversation_id: &str, body: &CloudAddMembersRequest) -> Result<CloudConversation, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/members", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Remove a group conversation member
    pub async fn client_members_delete(&self, conversation_id: &str, user_id: &str) -> Result<(), SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/members/{}", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false)), serialize_path_parameter(user_id, PathParameterSpec::new("userId", "simple", false))));
        self.client.delete(&path, None, None).await
    }

    /// Update a conversation member
    pub async fn client_members_update(&self, conversation_id: &str, user_id: &str, body: &CloudUpdateMemberRequest) -> Result<CloudMember, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/members/{}", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false)), serialize_path_parameter(user_id, PathParameterSpec::new("userId", "simple", false))));
        self.client.patch(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Leave a conversation
    pub async fn client_conversations_leave(&self, conversation_id: &str) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/leave", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.post(&path, Option::<&serde_json::Value>::None, None, None, None).await
    }

    /// Dissolve a group conversation
    pub async fn client_conversations_dissolve(&self, conversation_id: &str) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/dissolve", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.post(&path, Option::<&serde_json::Value>::None, None, None, None).await
    }

    /// Transfer group ownership
    pub async fn client_conversations_transfer(&self, conversation_id: &str, body: &CloudTransferOwnerRequest) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/transfer", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Update per-user conversation preferences
    pub async fn client_conversations_preferences_update(&self, conversation_id: &str, body: &CloudConversationPreferencesRequest) -> Result<CloudConversationPreferences, SdkworkError> {
        let path = im_path(&format!("/cloud/client/conversations/{}/preferences", serialize_path_parameter(conversation_id, PathParameterSpec::new("conversationId", "simple", false))));
        self.client.put(&path, Some(body), None, None, Some("application/json")).await
    }

    /// List per-user sync events after a sequence
    pub async fn client_sync_list(&self, since: Option<&str>, page_size: Option<i64>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("since", since, "form", true, false, None),
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&"/cloud/client/sync".to_string()), &query);
        self.client.get(&path, None, None).await
    }

    /// List the current user devices
    pub async fn client_me_devices_list(&self) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&"/cloud/client/me/devices".to_string());
        self.client.get(&path, None, None).await
    }

    /// Revoke a user device and its sessions
    pub async fn client_me_devices_delete(&self, device_id: &str) -> Result<(), SdkworkError> {
        let path = im_path(&format!("/cloud/client/me/devices/{}", serialize_path_parameter(device_id, PathParameterSpec::new("deviceId", "simple", false))));
        self.client.delete(&path, None, None).await
    }

    /// Revoke a user session
    pub async fn client_sessions_revoke(&self, session_id: &str) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&format!("/cloud/client/sessions/{}/revoke", serialize_path_parameter(session_id, PathParameterSpec::new("sessionId", "simple", false))));
        self.client.post(&path, Option::<&serde_json::Value>::None, None, None, None).await
    }

    /// Revoke the current user session
    pub async fn client_logout(&self) -> Result<serde_json::Value, SdkworkError> {
        let path = im_path(&"/cloud/client/logout".to_string());
        self.client.post(&path, Option::<&serde_json::Value>::None, None, None, None).await
    }

    /// List application game rooms
    pub async fn game_rooms_list(&self, page_size: Option<i64>, cursor: Option<&str>, status: Option<&str>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
            QueryParameterSpec::new("cursor", cursor, "form", true, false, None),
            QueryParameterSpec::new("status", status, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&"/cloud/game_rooms".to_string()), &query);
        self.client.get(&path, None, None).await
    }

    /// Create an application game room
    pub async fn game_rooms_create(&self, body: &CloudCreateGameRoomRequest) -> Result<CloudGameRoom, SdkworkError> {
        let path = im_path(&"/cloud/game_rooms".to_string());
        self.client.post(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Retrieve an application game room
    pub async fn game_rooms_retrieve(&self, room_id: &str) -> Result<CloudGameRoom, SdkworkError> {
        let path = im_path(&format!("/cloud/game_rooms/{}", serialize_path_parameter(room_id, PathParameterSpec::new("roomId", "simple", false))));
        self.client.get(&path, None, None).await
    }

    /// Update an application game room
    pub async fn game_rooms_update(&self, room_id: &str, body: &CloudUpdateGameRoomRequest) -> Result<CloudGameRoom, SdkworkError> {
        let path = im_path(&format!("/cloud/game_rooms/{}", serialize_path_parameter(room_id, PathParameterSpec::new("roomId", "simple", false))));
        self.client.patch(&path, Some(body), None, None, Some("application/json")).await
    }

    /// Dissolve an application game room
    pub async fn game_rooms_delete(&self, room_id: &str) -> Result<(), SdkworkError> {
        let path = im_path(&format!("/cloud/game_rooms/{}", serialize_path_parameter(room_id, PathParameterSpec::new("roomId", "simple", false))));
        self.client.delete(&path, None, None).await
    }

    /// List active application game rooms
    pub async fn client_game_rooms_list(&self, page_size: Option<i64>, cursor: Option<&str>) -> Result<serde_json::Value, SdkworkError> {
        let query = build_query_string(&[
            QueryParameterSpec::new("page_size", page_size, "form", true, false, None),
            QueryParameterSpec::new("cursor", cursor, "form", true, false, None),
        ]);
        let path = append_query_string(im_path(&"/cloud/client/game_rooms".to_string()), &query);
        self.client.get(&path, None, None).await
    }

    /// Join a game room
    pub async fn client_game_rooms_join(&self, room_id: &str) -> Result<CloudGameRoom, SdkworkError> {
        let path = im_path(&format!("/cloud/client/game_rooms/{}/join", serialize_path_parameter(room_id, PathParameterSpec::new("roomId", "simple", false))));
        self.client.post(&path, Option::<&serde_json::Value>::None, None, None, None).await
    }

    /// Leave a game room
    pub async fn client_game_rooms_leave(&self, room_id: &str) -> Result<CloudGameRoom, SdkworkError> {
        let path = im_path(&format!("/cloud/client/game_rooms/{}/leave", serialize_path_parameter(room_id, PathParameterSpec::new("roomId", "simple", false))));
        self.client.post(&path, Option::<&serde_json::Value>::None, None, None, None).await
    }

}

struct PathParameterSpec<'a> {
    name: &'a str,
    style: &'a str,
    explode: bool,
}

impl<'a> PathParameterSpec<'a> {
    fn new(name: &'a str, style: &'a str, explode: bool) -> Self {
        Self { name, style, explode }
    }
}

fn serialize_path_parameter<T: serde::Serialize>(value: T, spec: PathParameterSpec<'_>) -> String {
    let value = serde_json::to_value(value).unwrap_or(serde_json::Value::Null);
    if value.is_null() {
        return String::new();
    }
    let style = if spec.style.is_empty() { "simple" } else { spec.style };
    match value {
        serde_json::Value::Array(values) => serialize_path_array(spec.name, &values, style, spec.explode),
        serde_json::Value::Object(values) => serialize_path_object(spec.name, &values, style, spec.explode),
        value => format!("{}{}", path_primitive_prefix(spec.name, style), percent_encode(&primitive_to_string(&value))),
    }
}

fn serialize_path_array(name: &str, values: &[serde_json::Value], style: &str, explode: bool) -> String {
    let serialized = values
        .iter()
        .filter(|value| !value.is_null())
        .map(|value| percent_encode(&primitive_to_string(value)))
        .collect::<Vec<_>>();
    if serialized.is_empty() {
        return path_prefix(name, style);
    }
    if style == "matrix" {
        if explode {
            return serialized.iter().map(|item| format!(";{}={}", name, item)).collect::<Vec<_>>().join("");
        }
        return format!(";{}={}", name, serialized.join(","));
    }
    let separator = if explode { "." } else { "," };
    format!("{}{}", path_prefix(name, style), serialized.join(separator))
}

fn serialize_path_object(
    name: &str,
    values: &serde_json::Map<String, serde_json::Value>,
    style: &str,
    explode: bool,
) -> String {
    let mut entries = Vec::new();
    let mut exploded = Vec::new();
    for (key, value) in values {
        if value.is_null() {
            continue;
        }
        let escaped_key = percent_encode(key);
        let escaped_value = percent_encode(&primitive_to_string(value));
        if explode {
            if style == "matrix" {
                exploded.push(format!(";{}={}", escaped_key, escaped_value));
            } else {
                exploded.push(format!("{}={}", escaped_key, escaped_value));
            }
        } else {
            entries.push(escaped_key);
            entries.push(escaped_value);
        }
    }
    if style == "matrix" {
        if explode {
            return exploded.join("");
        }
        return format!(";{}={}", name, entries.join(","));
    }
    if explode {
        let separator = if style == "label" { "." } else { "," };
        return format!("{}{}", path_prefix(name, style), exploded.join(separator));
    }
    format!("{}{}", path_prefix(name, style), entries.join(","))
}

fn path_prefix(name: &str, style: &str) -> String {
    match style {
        "label" => ".".to_string(),
        "matrix" => format!(";{}", name),
        _ => String::new(),
    }
}

fn path_primitive_prefix(name: &str, style: &str) -> String {
    if style == "matrix" {
        format!(";{}=", name)
    } else {
        path_prefix(name, style)
    }
}


struct QueryParameterSpec<'a> {
    name: &'a str,
    value: serde_json::Value,
    style: &'a str,
    explode: bool,
    allow_reserved: bool,
    content_type: Option<&'a str>,
}

impl<'a> QueryParameterSpec<'a> {
    fn new<T: serde::Serialize>(
        name: &'a str,
        value: T,
        style: &'a str,
        explode: bool,
        allow_reserved: bool,
        content_type: Option<&'a str>,
    ) -> Self {
        Self {
            name,
            value: serde_json::to_value(value).unwrap_or(serde_json::Value::Null),
            style,
            explode,
            allow_reserved,
            content_type,
        }
    }
}

fn build_query_string(parameters: &[QueryParameterSpec<'_>]) -> String {
    let mut pairs = Vec::new();
    for parameter in parameters {
        append_serialized_parameter(&mut pairs, parameter);
    }
    pairs.join("&")
}

fn append_serialized_parameter(pairs: &mut Vec<String>, parameter: &QueryParameterSpec<'_>) {
    if parameter.value.is_null() {
        return;
    }
    if parameter.content_type.is_some() {
        pairs.push(format!(
            "{}={}",
            percent_encode(parameter.name),
            encode_query_value(&parameter.value.to_string(), parameter.allow_reserved)
        ));
        return;
    }

    let style = if parameter.style.is_empty() { "form" } else { parameter.style };
    match &parameter.value {
        serde_json::Value::Array(values) => append_array_parameter(pairs, parameter.name, values, style, parameter.explode, parameter.allow_reserved),
        serde_json::Value::Object(values) if style == "deepObject" => append_deep_object_parameter(pairs, parameter.name, values, parameter.allow_reserved),
        serde_json::Value::Object(values) => append_object_parameter(pairs, parameter.name, values, style, parameter.explode, parameter.allow_reserved),
        value => pairs.push(format!("{}={}", percent_encode(parameter.name), encode_query_value(&primitive_to_string(value), parameter.allow_reserved))),
    }
}

fn append_array_parameter(
    pairs: &mut Vec<String>,
    name: &str,
    values: &[serde_json::Value],
    style: &str,
    explode: bool,
    allow_reserved: bool,
) {
    let serialized = values.iter().filter(|value| !value.is_null()).map(primitive_to_string).collect::<Vec<_>>();
    if serialized.is_empty() {
        return;
    }
    if style == "form" && explode {
        for item in serialized {
            pairs.push(format!("{}={}", percent_encode(name), encode_query_value(&item, allow_reserved)));
        }
        return;
    }
    pairs.push(format!("{}={}", percent_encode(name), encode_query_value(&serialized.join(","), allow_reserved)));
}

fn append_object_parameter(
    pairs: &mut Vec<String>,
    name: &str,
    values: &serde_json::Map<String, serde_json::Value>,
    style: &str,
    explode: bool,
    allow_reserved: bool,
) {
    let mut serialized = Vec::new();
    for (key, value) in values {
        if value.is_null() {
            continue;
        }
        if style == "form" && explode {
            pairs.push(format!("{}={}", percent_encode(key), encode_query_value(&primitive_to_string(value), allow_reserved)));
        } else {
            serialized.push(key.clone());
            serialized.push(primitive_to_string(value));
        }
    }
    if !serialized.is_empty() {
        pairs.push(format!("{}={}", percent_encode(name), encode_query_value(&serialized.join(","), allow_reserved)));
    }
}

fn append_deep_object_parameter(
    pairs: &mut Vec<String>,
    name: &str,
    values: &serde_json::Map<String, serde_json::Value>,
    allow_reserved: bool,
) {
    for (key, value) in values {
        if !value.is_null() {
            pairs.push(format!("{}={}", percent_encode(&format!("{}[{}]", name, key)), encode_query_value(&primitive_to_string(value), allow_reserved)));
        }
    }
}

fn encode_query_value(value: &str, allow_reserved: bool) -> String {
    let mut encoded = percent_encode(value);
    if !allow_reserved {
        return encoded;
    }
    for (escaped, reserved) in [
        ("%3A", ":"), ("%2F", "/"), ("%3F", "?"), ("%23", "#"),
        ("%5B", "["), ("%5D", "]"), ("%40", "@"), ("%21", "!"),
        ("%24", "$"), ("%26", "&"), ("%27", "'"), ("%28", "("),
        ("%29", ")"), ("%2A", "*"), ("%2B", "+"), ("%2C", ","),
        ("%3B", ";"), ("%3D", "="),
    ] {
        encoded = encoded.replace(escaped, reserved);
    }
    encoded
}

fn primitive_to_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(value) => value.clone(),
        serde_json::Value::Number(value) => value.to_string(),
        serde_json::Value::Bool(value) => value.to_string(),
        other => other.to_string(),
    }
}

fn percent_encode(value: &str) -> String {
    value
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                vec![byte as char]
            }
            _ => format!("%{:02X}", byte).chars().collect(),
        })
        .collect()
}
