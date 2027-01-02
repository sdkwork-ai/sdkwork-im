//! Application-scoped conversations, membership, messages, read cursors, and
//! per-user sync events.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Duration, Utc};
use im_domain_core::moderation::{ModerationAction, ModerationRequest};
use postgres::GenericClient;
use serde_json::{Value, json};

use crate::application::{
    normalize_limit, normalize_name, normalize_object, normalize_optional_text, normalize_token,
};
use crate::db::{
    CloudService, decode_conversation_cursor, decode_id_cursor, encode_cursor, new_id,
    validate_app_scope, validate_user_scope,
};
use crate::error::CloudError;
use crate::model::{
    AddMembersRequest, AppScope, ConversationCursor, ConversationMemberView, ConversationPageView,
    ConversationPreferencesRequest, ConversationPreferencesView, ConversationView,
    CreateGameRoomRequest, CreateGroupConversationRequest, CursorPage, EditMessageRequest,
    GameRoomPageView, GameRoomView, IdCursor, MarkReadRequest,
    MessagePageView, MessageView, PageInfo, ReadCursorView, SendMessageRequest,
    SyncEventPageView, SyncEventView,
    TransferOwnerRequest, UpdateConversationRequest, UpdateGameRoomRequest, UpdateMemberRequest,
    UserScope,
};
use sdkwork_utils_rust::sha256_hash;

const CONVERSATION_COLUMNS: &str = "c.conversation_id, c.conversation_type, c.name, \
    c.avatar_url, c.announcement, c.owner_user_id, c.member_count, c.max_members, c.status, \
    c.last_message_id, c.last_message_seq, c.last_message_at, c.last_message_summary, \
    c.created_at, c.updated_at";

const MESSAGE_COLUMNS: &str = "conversation_id, message_seq, message_id, sender_kind, \
    sender_user_id, client_msg_id, message_type, payload_json, reply_to_message_id, status, \
    created_at, updated_at, edited_at, recalled_at";

const DETAIL_MESSAGE_COLUMNS: &str = "m.conversation_id, m.message_seq, m.message_id, \
    m.sender_kind, m.sender_user_id, m.client_msg_id, m.message_type, \
    d.payload_json AS payload_json, m.reply_to_message_id, m.status, m.created_at, \
    m.updated_at, m.edited_at, m.recalled_at";

const MESSAGE_DETAIL_JOIN: &str = "INNER JOIN im_cloud_messages_detail AS d \
    ON d.tenant_id = m.tenant_id AND d.organization_id = m.organization_id \
    AND d.application_id = m.application_id AND d.environment = m.environment \
    AND d.conversation_id = m.conversation_id AND d.message_seq = m.message_seq";

const MEMBER_COLUMNS: &str = "conversation_id, user_id, role, state, nickname, muted_until, \
    joined_at";

const MAX_MESSAGE_PAYLOAD_BYTES: usize = 256 * 1024;
const MAX_GROUP_MEMBERS: i64 = 100_000;
const DEFAULT_GROUP_MAX_MEMBERS: i64 = 500;
const GAME_ROOM_SETTINGS_KEY: &str = "sdkwork.gameRoom";
const GAME_ROOM_COLUMNS: &str = "conversation_id, name, owner_user_id, status, member_count, \
    max_members, settings_json, created_at, updated_at, dissolved_at";
const MESSAGE_RECALL_WINDOW_SECONDS: i64 = 24 * 60 * 60;
const MESSAGE_EDIT_WINDOW_SECONDS: i64 = 15 * 60;

impl CloudService {
    // -- conversations ----------------------------------------------------

    pub fn create_direct_conversation_sync(
        &self,
        user: &UserScope,
        peer_user_id: &str,
    ) -> Result<ConversationView, CloudError> {
        validate_user_scope(user)?;
        let peer_user_id = normalize_user_id(peer_user_id)?;
        let (first, second) = if user.user_id <= peer_user_id {
            (user.user_id.as_str(), peer_user_id.as_str())
        } else {
            (peer_user_id.as_str(), user.user_id.as_str())
        };
        let direct_key = sha256_hash(format!("{first}\u{1f}{second}").as_bytes());
        let app = &user.app;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        // Serialize concurrent opens of the same direct pair. A row lock on the
        // conversation cannot help before the row exists: without this
        // transaction-scoped advisory lock two simultaneous creations both miss
        // the lookup and one fails on the unique direct_key index instead of
        // returning the shared conversation.
        tx.query_one(
            "SELECT pg_advisory_xact_lock(hashtextextended($1, 0))",
            &[&format!(
                "im_cloud_direct:{}\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{direct_key}",
                app.tenant_id, app.organization_id, app.application_id, app.environment
            )],
        )?;
        // Validate the peer inside the same transaction/connection so the
        // direct-chat open path does not acquire a second pooled connection.
        let peer_status: Option<String> = tx
            .query_opt(
                "SELECT status FROM im_cloud_users \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND user_id = $5",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &peer_user_id,
                ],
            )?
            .map(|row| row.get(0));
        match peer_status.as_deref() {
            None => return Err(CloudError::not_found("application user not found")),
            Some("active") => {}
            Some(_) => {
                return Err(CloudError::forbidden(
                    "the peer application user is not active",
                ));
            }
        }
        if peer_user_id == user.user_id {
            return Err(CloudError::bad_request(
                "a direct conversation requires two different users",
            ));
        }
        let existing: Option<(String, String)> = tx
            .query_opt(
                "SELECT conversation_id, status FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND direct_key = $5 FOR UPDATE",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &direct_key,
                ],
            )?
            .map(|row| (row.get(0), row.get(1)));
        let mut created_new = false;
        let conversation_id = match existing {
            Some((conversation_id, status)) => {
                if status != "active" {
                    return Err(CloudError::conflict(
                        "the direct conversation has been dissolved and cannot be reopened",
                    ));
                }
                upsert_direct_members(
                    &mut tx,
                    app,
                    &conversation_id,
                    &[user.user_id.clone(), peer_user_id.clone()],
                )?;
                tx.execute(
                    "UPDATE im_cloud_conversations SET member_count = 2, updated_at = NOW() \
                     WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                       AND environment = $4 AND conversation_id = $5",
                    &[
                        &app.tenant_id,
                        &app.organization_id,
                        &app.application_id,
                        &app.environment,
                        &conversation_id,
                    ],
                )?;
                conversation_id
            }
            None => {
                created_new = true;
                let conversation_id = new_id("imconv", 24);
                tx.execute(
                    "WITH inserted AS ( \
                     INSERT INTO im_cloud_conversations \
                     (tenant_id, organization_id, application_id, environment, conversation_id, \
                      conversation_type, name, member_count, max_members, status, direct_key, \
                      created_by) \
                     VALUES ($1, $2, $3, $4, $5, 'direct', '', 2, 2, 'active', $6, $7) \
                     RETURNING tenant_id, organization_id, application_id, environment, \
                        conversation_id, settings_json, created_at, updated_at) \
                     INSERT INTO im_cloud_conversations_detail \
                     (tenant_id, organization_id, application_id, environment, conversation_id, \
                      settings_json, created_at, updated_at) \
                     SELECT tenant_id, organization_id, application_id, environment, \
                        conversation_id, settings_json, created_at, updated_at FROM inserted \
                     WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
                    &[
                        &app.tenant_id,
                        &app.organization_id,
                        &app.application_id,
                        &app.environment,
                        &conversation_id,
                        &direct_key,
                        &user.user_id,
                    ],
                )?;
                tx.execute(
                    "INSERT INTO im_cloud_conversation_counters \
                     (tenant_id, organization_id, application_id, environment, conversation_id) \
                     VALUES ($1, $2, $3, $4, $5)",
                    &[
                        &app.tenant_id,
                        &app.organization_id,
                        &app.application_id,
                        &app.environment,
                        &conversation_id,
                    ],
                )?;
                upsert_direct_members(
                    &mut tx,
                    app,
                    &conversation_id,
                    &[user.user_id.clone(), peer_user_id.clone()],
                )?;
                conversation_id
            }
        };
        if created_new {
            append_conversation_event(
                &mut tx,
                app,
                &conversation_id,
                "conversation.created",
                &json!({
                    "conversationId": conversation_id,
                    "conversationType": "direct",
                    "createdBy": user.user_id,
                }),
            )?;
        }
        let view = load_conversation_view(
            &mut tx,
            app,
            &conversation_id,
            Some(&user.user_id),
        )?
        .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn create_group_conversation_sync(
        &self,
        creator: &UserScope,
        request: &CreateGroupConversationRequest,
        allow_owner_override: bool,
    ) -> Result<ConversationView, CloudError> {
        validate_user_scope(creator)?;
        let name = normalize_name(&request.name, 128, "group name")?;
        let avatar_url =
            normalize_optional_text(request.avatar_url.as_deref(), 2048, "avatar URL")?;
        let max_members = request.max_members.unwrap_or(DEFAULT_GROUP_MAX_MEMBERS);
        if !(2..=MAX_GROUP_MEMBERS).contains(&max_members) {
            return Err(CloudError::bad_request(format!(
                "maxMembers must be between 2 and {MAX_GROUP_MEMBERS}"
            )));
        }
        let owner_user_id = match request.owner_user_id.as_deref() {
            Some(value) if allow_owner_override => value.trim().to_owned(),
            Some(value) if value.trim() != creator.user_id => {
                return Err(CloudError::forbidden(
                    "a client can only create groups owned by itself",
                ));
            }
            _ => creator.user_id.clone(),
        };
        let mut members: Vec<String> = vec![owner_user_id.clone()];
        for member in &request.member_user_ids {
            let member = member.trim();
            if member.is_empty() {
                return Err(CloudError::bad_request(
                    "member user ids must not be empty",
                ));
            }
            if !members.iter().any(|existing| existing == member) {
                members.push(member.to_owned());
            }
        }
        if members.len() == 1 {
            return Err(CloudError::bad_request(
                "a group conversation requires at least two members",
            ));
        }
        if members.len() as i64 > max_members {
            return Err(CloudError::bad_request(
                "member count exceeds maxMembers",
            ));
        }
        if members.len() > 500 {
            return Err(CloudError::bad_request(
                "at most 500 members can be added when creating a group",
            ));
        }
        let app = &creator.app;
        let conversation_id = new_id("imconv", 24);
        let mut client = self.connection()?;
        // Validate every requested member in one set-based lookup instead of
        // one round trip per member (groups may hold hundreds of members).
        let user_rows = client.query(
            "SELECT user_id, status FROM im_cloud_users \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = ANY($5::text[])",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &members,
            ],
        )?;
        let user_statuses: HashMap<String, String> = user_rows
            .iter()
            .map(|row| (row.get("user_id"), row.get("status")))
            .collect();
        match user_statuses.get(&owner_user_id) {
            None => return Err(CloudError::not_found("application user not found")),
            Some(status) if status != "active" => {
                return Err(CloudError::forbidden("the group owner is not active"));
            }
            Some(_) => {}
        }
        for member in &members {
            match user_statuses.get(member) {
                None => return Err(CloudError::not_found("application user not found")),
                Some(status) if status != "active" => {
                    return Err(CloudError::bad_request(format!(
                        "application user {member} is not active"
                    )));
                }
                Some(_) => {}
            }
        }
        let mut tx = client.transaction()?;
        tx.execute(
            "WITH inserted AS ( \
             INSERT INTO im_cloud_conversations \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              conversation_type, name, avatar_url, owner_user_id, member_count, max_members, \
              status, created_by) \
             VALUES ($1, $2, $3, $4, $5, 'group', $6, $7, $8, $9, $10, 'active', $11) \
             RETURNING tenant_id, organization_id, application_id, environment, \
                conversation_id, settings_json, created_at, updated_at) \
             INSERT INTO im_cloud_conversations_detail \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              settings_json, created_at, updated_at) \
             SELECT tenant_id, organization_id, application_id, environment, \
                conversation_id, settings_json, created_at, updated_at FROM inserted \
             WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &name,
                &avatar_url,
                &owner_user_id,
                &(members.len() as i32),
                &(max_members as i32),
                &creator.user_id,
            ],
        )?;
        tx.execute(
            "INSERT INTO im_cloud_conversation_counters \
             (tenant_id, organization_id, application_id, environment, conversation_id) \
             VALUES ($1, $2, $3, $4, $5)",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
            ],
        )?;
        tx.execute(
            "INSERT INTO im_cloud_conversation_members \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              user_id, role, state, joined_at) \
             SELECT $1, $2, $3, $4, $5, member.user_id, \
                    CASE WHEN member.user_id = $7 THEN 'owner' ELSE 'member' END, \
                    'joined', NOW() \
             FROM unnest($6::text[]) AS member(user_id)",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &members,
                &owner_user_id,
            ],
        )?;
        tx.execute(
            "INSERT INTO im_cloud_read_cursors \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              user_id) \
             SELECT $1, $2, $3, $4, $5, member.user_id \
             FROM unnest($6::text[]) AS member(user_id)",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &members,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            app,
            &conversation_id,
            "conversation.created",
            &json!({
                "conversationId": conversation_id,
                "conversationType": "group",
                "createdBy": creator.user_id,
            }),
        )?;
        let view = load_conversation_view(
            &mut tx,
            app,
            &conversation_id,
            Some(&owner_user_id),
        )?
        .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn get_conversation_sync(
        &self,
        user: &UserScope,
        conversation_id: &str,
    ) -> Result<ConversationView, CloudError> {
        validate_user_scope(user)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let mut client = self.connection()?;
        match load_conversation_view(
            &mut *client,
            &user.app,
            &conversation_id,
            Some(&user.user_id),
        )? {
            Some(view) => Ok(view),
            None => {
                let joined: Option<i32> = client
                    .query_opt(
                        "SELECT 1 FROM im_cloud_conversation_members \
                         WHERE tenant_id = $1 AND organization_id = $2 \
                           AND application_id = $3 AND environment = $4 \
                           AND conversation_id = $5 AND user_id = $6 AND state = 'joined'",
                        &[
                            &user.app.tenant_id,
                            &user.app.organization_id,
                            &user.app.application_id,
                            &user.app.environment,
                            &conversation_id,
                            &user.user_id,
                        ],
                    )?
                    .map(|row| row.get(0));
                if joined.is_some() {
                    Err(CloudError::not_found("conversation not found"))
                } else {
                    Err(CloudError::forbidden(
                        "the user is not a member of this conversation",
                    ))
                }
            }
        }
    }

    pub fn list_conversations_sync(
        &self,
        user: &UserScope,
        limit: i64,
        cursor: Option<&str>,
    ) -> Result<ConversationPageView, CloudError> {
        validate_user_scope(user)?;
        let limit = normalize_limit(limit, 30, 100)?;
        let cursor = decode_conversation_cursor(cursor)?;
        let (has_cursor, cursor_at, cursor_id) = match &cursor {
            Some(cursor) => (true, cursor.at, Some(cursor.id.clone())),
            None => (false, None, None),
        };
        let app = &user.app;
        let mut client = self.connection()?;
        let rows = client.query(
            &format!(
                "SELECT {CONVERSATION_COLUMNS}, COALESCE(r.read_seq, 0) AS read_seq, \
                        COALESCE(pinned.pinned, FALSE) AS pinned, \
                        COALESCE(pinned.muted, FALSE) AS muted \
                 FROM im_cloud_conversations c \
                 JOIN im_cloud_conversation_members m \
                   ON m.tenant_id = c.tenant_id AND m.organization_id = c.organization_id \
                  AND m.application_id = c.application_id AND m.environment = c.environment \
                  AND m.conversation_id = c.conversation_id \
                 LEFT JOIN im_cloud_read_cursors r \
                   ON r.tenant_id = c.tenant_id AND r.organization_id = c.organization_id \
                  AND r.application_id = c.application_id AND r.environment = c.environment \
                  AND r.conversation_id = c.conversation_id AND r.user_id = $5 \
                 LEFT JOIN im_cloud_conversation_preferences pinned \
                   ON pinned.tenant_id = c.tenant_id AND pinned.organization_id = c.organization_id \
                  AND pinned.application_id = c.application_id \
                  AND pinned.environment = c.environment \
                  AND pinned.conversation_id = c.conversation_id AND pinned.user_id = $5 \
                 WHERE c.tenant_id = $1 AND c.organization_id = $2 AND c.application_id = $3 \
                   AND c.environment = $4 AND m.user_id = $5 AND m.state = 'joined' \
                   AND c.status = 'active' AND COALESCE(pinned.hidden, FALSE) = FALSE \
                   AND ($6 = FALSE OR ( \
                       ($7::timestamptz IS NULL AND c.last_message_at IS NULL \
                        AND c.conversation_id < $8) \
                       OR ($7::timestamptz IS NOT NULL AND (c.last_message_at IS NULL \
                        OR c.last_message_at < $7 \
                        OR (c.last_message_at = $7 AND c.conversation_id < $8))) \
                   )) \
                 ORDER BY c.last_message_at DESC NULLS LAST, c.conversation_id DESC \
                 LIMIT $9"
            ),
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &user.user_id,
                &has_cursor,
                &cursor_at,
                &cursor_id,
                &(limit + 1),
            ],
        )?;
        let has_more = rows.len() as i64 > limit;
        let page_rows: Vec<&postgres::Row> = rows.iter().take(limit as usize).collect();
        // Batch-hydrate the direct-chat peer for the whole page in one query:
        // the page query above is the only other statement, so the pagination
        // path issues a constant number of statements regardless of page size.
        let direct_ids: Vec<String> = page_rows
            .iter()
            .filter(|row| row.get::<_, String>("conversation_type") == "direct")
            .map(|row| row.get::<_, String>("conversation_id"))
            .collect();
        let mut peer_by_conversation: HashMap<String, String> = HashMap::new();
        if !direct_ids.is_empty() {
            let peer_rows = client.query(
                "SELECT conversation_id, MIN(user_id) AS peer_user_id \
                 FROM im_cloud_conversation_members \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = ANY($5::text[]) \
                   AND user_id <> $6 AND state = 'joined' \
                 GROUP BY conversation_id",
                &[
                    &user.app.tenant_id,
                    &user.app.organization_id,
                    &user.app.application_id,
                    &user.app.environment,
                    &direct_ids,
                    &user.user_id,
                ],
            )?;
            for peer_row in &peer_rows {
                peer_by_conversation.insert(
                    peer_row.get("conversation_id"),
                    peer_row.get("peer_user_id"),
                );
            }
        }
        let mut items = Vec::with_capacity(page_rows.len());
        for row in page_rows {
            let conversation_id: String = row.get("conversation_id");
            let peer_user_id = peer_by_conversation.get(&conversation_id).cloned();
            items.push(conversation_from_joined_row(row, peer_user_id));
        }
        let next_cursor = if has_more {
            items
                .last()
                .map(|view| {
                    encode_cursor(&ConversationCursor {
                        at: view.last_message_at,
                        id: view.conversation_id.clone(),
                    })
                })
                .transpose()?
        } else {
            None
        };
        Ok(ConversationPageView {
            items,
            page_info: PageInfo::cursor(has_more, next_cursor),
        })
    }

    pub fn update_conversation_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        request: &UpdateConversationRequest,
    ) -> Result<ConversationView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        // Lock the conversation before reading the actor role so a concurrent
        // transfer of ownership or role change serializes with the update.
        lock_conversation(&mut tx, &actor.app, &conversation_id)?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        if !matches!(actor_member.role.as_str(), "owner" | "admin") {
            return Err(CloudError::forbidden(
                "only the owner or an administrator can update the conversation",
            ));
        }
        let (conversation_type, current_name, current_avatar, current_announcement): (
            String,
            String,
            Option<String>,
            String,
        ) = tx
            .query_one(
                "SELECT conversation_type, name, avatar_url, announcement \
                 FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 \
                 FOR UPDATE",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                ],
            )
            .map(|row| (row.get(0), row.get(1), row.get(2), row.get(3)))?;
        if conversation_type != "group" && (request.name.is_some() || request.announcement.is_some()) {
            return Err(CloudError::bad_request(
                "only group conversations support name and announcement updates",
            ));
        }
        let name = match request.name.as_deref() {
            Some(value) => normalize_name(value, 128, "group name")?,
            None => current_name,
        };
        let avatar_url = match &request.avatar_url {
            Some(value) => normalize_optional_text(Some(value.as_str()), 2048, "avatar URL")?,
            None => current_avatar,
        };
        let announcement = match request.announcement.as_deref() {
            Some(value) => {
                if value.chars().count() > 2000 || value.chars().any(char::is_control) {
                    return Err(CloudError::bad_request(
                        "announcement must be at most 2000 characters without control characters",
                    ));
                }
                value.trim().to_owned()
            }
            None => current_announcement,
        };
        tx.execute(
            "UPDATE im_cloud_conversations \
             SET name = $6, avatar_url = $7, announcement = $8, updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &name,
                &avatar_url,
                &announcement,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            &actor.app,
            &conversation_id,
            "conversation.updated",
            &json!({"conversationId": conversation_id, "updatedBy": actor.user_id}),
        )?;
        let view = load_conversation_view(
            &mut tx,
            &actor.app,
            &conversation_id,
            Some(&actor.user_id),
        )?
        .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        tx.commit()?;
        Ok(view)
    }

    // -- game rooms (tenant/application scoped) ---------------------------

    pub fn create_game_room_sync(
        &self,
        app: &AppScope,
        request: &CreateGameRoomRequest,
        actor_id: &str,
    ) -> Result<GameRoomView, CloudError> {
        validate_app_scope(app)?;
        let game_id = normalize_name(&request.game_id, 64, "gameId")?;
        let name = normalize_name(&request.name, 128, "game room name")?;
        let owner_user_id = normalize_user_id(&request.owner_user_id)?;
        let metadata = normalize_object(request.metadata.clone(), "metadata")?;
        let max_members = request.max_members.unwrap_or(DEFAULT_GROUP_MAX_MEMBERS);
        if !(1..=MAX_GROUP_MEMBERS).contains(&max_members) {
            return Err(CloudError::bad_request(format!(
                "maxMembers must be between 1 and {MAX_GROUP_MEMBERS}"
            )));
        }
        let mut members: Vec<String> = vec![owner_user_id.clone()];
        for member in &request.member_user_ids {
            let member = normalize_user_id(member)?;
            if !members.iter().any(|existing| existing == &member) {
                members.push(member);
            }
        }
        if members.len() as i64 > max_members {
            return Err(CloudError::bad_request(
                "member count exceeds maxMembers",
            ));
        }
        if members.len() > 500 {
            return Err(CloudError::bad_request(
                "at most 500 members can be added when creating a game room",
            ));
        }
        let mut client = self.connection()?;
        let user_rows = client.query(
            "SELECT user_id, status FROM im_cloud_users \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = ANY($5::text[])",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &members,
            ],
        )?;
        let user_statuses: HashMap<String, String> = user_rows
            .iter()
            .map(|row| (row.get("user_id"), row.get("status")))
            .collect();
        for member in &members {
            match user_statuses.get(member) {
                None => return Err(CloudError::not_found("application user not found")),
                Some(status) if status != "active" => {
                    return Err(CloudError::bad_request(format!(
                        "application user {member} is not active"
                    )));
                }
                Some(_) => {}
            }
        }
        let conversation_id = new_id("imgroom", 24);
        let settings = json!({
            GAME_ROOM_SETTINGS_KEY: {
                "gameId": game_id,
                "metadata": metadata,
            }
        });
        let mut tx = client.transaction()?;
        tx.execute(
            "WITH inserted AS ( \
             INSERT INTO im_cloud_conversations \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              conversation_type, name, owner_user_id, member_count, max_members, \
              status, settings_json, created_by) \
             VALUES ($1, $2, $3, $4, $5, 'group', $6, $7, $8, $9, 'active', $10, $11) \
             RETURNING tenant_id, organization_id, application_id, environment, \
                conversation_id, settings_json, created_at, updated_at) \
             INSERT INTO im_cloud_conversations_detail \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              settings_json, created_at, updated_at) \
             SELECT tenant_id, organization_id, application_id, environment, \
                conversation_id, settings_json, created_at, updated_at FROM inserted \
             WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &name,
                &owner_user_id,
                &(members.len() as i32),
                &(max_members as i32),
                &settings,
                &actor_id,
            ],
        )?;
        tx.execute(
            "INSERT INTO im_cloud_conversation_counters \
             (tenant_id, organization_id, application_id, environment, conversation_id) \
             VALUES ($1, $2, $3, $4, $5)",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
            ],
        )?;
        tx.execute(
            "INSERT INTO im_cloud_conversation_members \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              user_id, role, state, joined_at) \
             SELECT $1, $2, $3, $4, $5, member.user_id, \
                    CASE WHEN member.user_id = $7 THEN 'owner' ELSE 'member' END, \
                    'joined', NOW() \
             FROM unnest($6::text[]) AS member(user_id)",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &members,
                &owner_user_id,
            ],
        )?;
        tx.execute(
            "INSERT INTO im_cloud_read_cursors \
             (tenant_id, organization_id, application_id, environment, conversation_id, user_id) \
             SELECT $1, $2, $3, $4, $5, member.user_id \
             FROM unnest($6::text[]) AS member(user_id)",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &members,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            app,
            &conversation_id,
            "game_room.created",
            &json!({
                "conversationId": conversation_id,
                "conversationType": "group",
                "gameId": game_id,
                "createdBy": actor_id,
            }),
        )?;
        let view = load_game_room_view(&mut tx, app, &conversation_id)?
            .ok_or_else(|| CloudError::not_found("game room not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn get_game_room_sync(
        &self,
        app: &AppScope,
        room_id: &str,
    ) -> Result<GameRoomView, CloudError> {
        validate_app_scope(app)?;
        let room_id = normalize_resource_id(room_id, "game room")?;
        let mut client = self.connection()?;
        load_game_room_view(&mut *client, app, &room_id)?
            .ok_or_else(|| CloudError::not_found("game room not found"))
    }

    pub fn list_game_rooms_sync(
        &self,
        app: &AppScope,
        limit: i64,
        cursor: Option<&str>,
        status: Option<&str>,
    ) -> Result<GameRoomPageView, CloudError> {
        validate_app_scope(app)?;
        let limit = normalize_limit(limit, 30, 100)?;
        let after = decode_id_cursor(cursor, "GameRooms")?;
        let status = match status.map(str::trim).filter(|value| !value.is_empty()) {
            Some(value) if matches!(value, "active" | "dissolved") => Some(value.to_owned()),
            Some(_) => {
                return Err(CloudError::bad_request(
                    "status must be active or dissolved",
                ));
            }
            None => None,
        };
        let mut client = self.connection()?;
        let rows = client.query(
            &format!(
                "SELECT {GAME_ROOM_COLUMNS} FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_type = 'group' \
                   AND settings_json ? '{GAME_ROOM_SETTINGS_KEY}' \
                   AND ($5::text IS NULL OR status = $5) \
                   AND ($6::text IS NULL OR conversation_id > $6) \
                 ORDER BY conversation_id ASC LIMIT $7"
            ),
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &status,
                &after,
                &(limit + 1),
            ],
        )?;
        let has_more = rows.len() as i64 > limit;
        let items: Vec<GameRoomView> = rows
            .iter()
            .take(limit as usize)
            .map(game_room_from_row)
            .collect();
        let next_cursor = if has_more {
            items
                .last()
                .map(|room| encode_cursor(&IdCursor { id: room.room_id.clone() }))
                .transpose()?
        } else {
            None
        };
        Ok(GameRoomPageView {
            items,
            page_info: PageInfo::cursor(has_more, next_cursor),
        })
    }

    pub fn update_game_room_sync(
        &self,
        app: &AppScope,
        room_id: &str,
        request: &UpdateGameRoomRequest,
        actor_id: &str,
    ) -> Result<GameRoomView, CloudError> {
        validate_app_scope(app)?;
        let room_id = normalize_resource_id(room_id, "game room")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let current = tx
            .query_opt(
                "SELECT name, member_count, max_members, settings_json \
                 FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 \
                   AND conversation_type = 'group' \
                   AND settings_json ? 'sdkwork.gameRoom' FOR UPDATE",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &room_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("game room not found"))?;
        let current_name: String = current.get("name");
        let member_count = i64::from(current.get::<_, i32>("member_count"));
        let current_max = i64::from(current.get::<_, i32>("max_members"));
        let mut settings: Value = current.get("settings_json");
        let next_name = match request.name.as_deref() {
            Some(name) => normalize_name(name, 128, "game room name")?,
            None => current_name,
        };
        let next_max = match request.max_members {
            Some(value) => {
                if !(1..=MAX_GROUP_MEMBERS).contains(&value) {
                    return Err(CloudError::bad_request(format!(
                        "maxMembers must be between 1 and {MAX_GROUP_MEMBERS}"
                    )));
                }
                if value < member_count {
                    return Err(CloudError::bad_request(
                        "maxMembers must not be smaller than the current member count",
                    ));
                }
                value
            }
            None => current_max,
        };
        if let Some(metadata) = request.metadata.as_ref() {
            let metadata = normalize_object(Some(metadata.clone()), "metadata")?;
            let room = settings
                .get_mut(GAME_ROOM_SETTINGS_KEY)
                .and_then(Value::as_object_mut)
                .ok_or_else(|| CloudError::internal("game room settings payload is invalid"))?;
            room.insert("metadata".to_owned(), metadata);
        }
        tx.execute(
            "UPDATE im_cloud_conversations \
             SET name = $6, max_members = $7, settings_json = $8, updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
                &next_name,
                &(next_max as i32),
                &settings,
            ],
        )?;
        tx.execute(
            "UPDATE im_cloud_conversations_detail \
             SET settings_json = $6, updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
                &settings,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            app,
            &room_id,
            "game_room.updated",
            &json!({"conversationId": room_id, "updatedBy": actor_id}),
        )?;
        let view = load_game_room_view(&mut tx, app, &room_id)?
            .ok_or_else(|| CloudError::not_found("game room not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn dissolve_game_room_sync(
        &self,
        app: &AppScope,
        room_id: &str,
        actor_id: &str,
    ) -> Result<(), CloudError> {
        validate_app_scope(app)?;
        let room_id = normalize_resource_id(room_id, "game room")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let exists = tx
            .query_opt(
                "SELECT 1 FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 \
                   AND conversation_type = 'group' \
                   AND settings_json ? 'sdkwork.gameRoom' FOR UPDATE",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &room_id,
                ],
            )?
            .is_some();
        if !exists {
            return Err(CloudError::not_found("game room not found"));
        }
        append_conversation_event(
            &mut tx,
            app,
            &room_id,
            "game_room.dissolved",
            &json!({"conversationId": room_id, "dissolvedBy": actor_id}),
        )?;
        tx.execute(
            "UPDATE im_cloud_conversations \
             SET status = 'dissolved', dissolved_at = NOW(), updated_at = NOW(), \
                 member_count = 0 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
            ],
        )?;
        tx.execute(
            "UPDATE im_cloud_conversation_members SET state = 'left', updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND state = 'joined'",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn join_game_room_sync(
        &self,
        user: &UserScope,
        room_id: &str,
    ) -> Result<GameRoomView, CloudError> {
        validate_user_scope(user)?;
        let room_id = normalize_resource_id(room_id, "game room")?;
        let app = &user.app;
        let mut client = self.connection()?;
        let active_users = client.query(
            "SELECT user_id, status FROM im_cloud_users \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = $5",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &user.user_id,
            ],
        )?;
        match active_users.first() {
            Some(row) if row.get::<_, String>("status") == "active" => {}
            Some(_) => return Err(CloudError::forbidden("application user is not active")),
            None => return Err(CloudError::not_found("application user not found")),
        }
        let mut tx = client.transaction()?;
        let room = tx
            .query_opt(
                "SELECT status, member_count, max_members FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 \
                   AND conversation_type = 'group' \
                   AND settings_json ? 'sdkwork.gameRoom' FOR UPDATE",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &room_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("game room not found"))?;
        if room.get::<_, String>("status") != "active" {
            return Err(CloudError::conflict("game room is dissolved"));
        }
        let existing_state: Option<String> = tx
            .query_opt(
                "SELECT state FROM im_cloud_conversation_members \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND user_id = $6",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &room_id,
                    &user.user_id,
                ],
            )?
            .map(|row| row.get("state"));
        if existing_state.as_deref() == Some("joined") {
            let view = load_game_room_view(&mut tx, app, &room_id)?
                .ok_or_else(|| CloudError::not_found("game room not found"))?;
            tx.commit()?;
            return Ok(view);
        }
        let max_members = i64::from(room.get::<_, i32>("max_members"));
        let member_count: i64 = tx.query_one(
            "SELECT COUNT(*)::bigint FROM im_cloud_conversation_members \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND state = 'joined'",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
            ],
        )?.get(0);
        if member_count >= max_members {
            return Err(CloudError::conflict("game room is full"));
        }
        tx.execute(
            "INSERT INTO im_cloud_conversation_members \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              user_id, role, state, joined_at) \
             VALUES ($1, $2, $3, $4, $5, $6, 'member', 'joined', NOW()) \
             ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                          conversation_id, user_id) \
             DO UPDATE SET state = 'joined', role = 'member', updated_at = NOW(), \
                 joined_at = COALESCE(im_cloud_conversation_members.joined_at, NOW())",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
                &user.user_id,
            ],
        )?;
        tx.execute(
            "INSERT INTO im_cloud_read_cursors \
             (tenant_id, organization_id, application_id, environment, conversation_id, user_id) \
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT DO NOTHING",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
                &user.user_id,
            ],
        )?;
        sync_game_room_member_count(&mut tx, app, &room_id)?;
        append_conversation_event(
            &mut tx,
            app,
            &room_id,
            "game_room.joined",
            &json!({"conversationId": room_id, "userId": user.user_id}),
        )?;
        let view = load_game_room_view(&mut tx, app, &room_id)?
            .ok_or_else(|| CloudError::not_found("game room not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn leave_game_room_sync(
        &self,
        user: &UserScope,
        room_id: &str,
    ) -> Result<GameRoomView, CloudError> {
        validate_user_scope(user)?;
        let room_id = normalize_resource_id(room_id, "game room")?;
        let app = &user.app;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let room = tx
            .query_opt(
                "SELECT status FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 \
                   AND conversation_type = 'group' \
                   AND settings_json ? 'sdkwork.gameRoom' FOR UPDATE",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &room_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("game room not found"))?;
        if room.get::<_, String>("status") != "active" {
            return Err(CloudError::conflict("game room is dissolved"));
        }
        let role: Option<String> = tx
            .query_opt(
                "SELECT role FROM im_cloud_conversation_members \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND user_id = $6 \
                   AND state = 'joined'",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &room_id,
                    &user.user_id,
                ],
            )?
            .map(|row| row.get("role"));
        let Some(role) = role else {
            return Err(CloudError::not_found(
                "the user is not a member of this game room",
            ));
        };
        if role == "owner" {
            return Err(CloudError::bad_request(
                "the game room owner must dissolve the room instead of leaving",
            ));
        }
        tx.execute(
            "UPDATE im_cloud_conversation_members SET state = 'left', updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND user_id = $6",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &room_id,
                &user.user_id,
            ],
        )?;
        sync_game_room_member_count(&mut tx, app, &room_id)?;
        append_conversation_event(
            &mut tx,
            app,
            &room_id,
            "game_room.left",
            &json!({"conversationId": room_id, "userId": user.user_id}),
        )?;
        let view = load_game_room_view(&mut tx, app, &room_id)?
            .ok_or_else(|| CloudError::not_found("game room not found"))?;
        tx.commit()?;
        Ok(view)
    }

    // -- membership -------------------------------------------------------

    pub fn list_members_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        limit: i64,
        cursor: Option<&str>,
    ) -> Result<CursorPage<ConversationMemberView>, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let limit = normalize_limit(limit, 100, 500)?;
        let fetch_limit = limit + 1;
        let after = decode_id_cursor(cursor, "Members")?;
        let mut client = self.connection()?;
        joined_member(&mut *client, &actor.app, &conversation_id, &actor.user_id)?;
        let rows = client.query(
            &format!(
                "SELECT {MEMBER_COLUMNS} FROM im_cloud_conversation_members \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND state = 'joined' \
                   AND ($6::text IS NULL OR user_id > $6) \
                 ORDER BY user_id ASC LIMIT $7"
            ),
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &after,
                &fetch_limit,
            ],
        )?;
        let has_more = rows.len() as i64 > limit;
        let items: Vec<ConversationMemberView> = rows
            .iter()
            .take(limit as usize)
            .map(member_from_row)
            .collect();
        let next_cursor = if has_more {
            items
                .last()
                .map(|member| encode_cursor(&IdCursor { id: member.user_id.clone() }))
                .transpose()?
        } else {
            None
        };
        Ok(CursorPage {
            items,
            page_info: PageInfo::cursor(has_more, next_cursor),
        })
    }

    pub fn add_members_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        request: &AddMembersRequest,
    ) -> Result<ConversationView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let mut targets: Vec<String> = Vec::new();
        for user_id in &request.user_ids {
            let user_id = user_id.trim();
            if user_id.is_empty() {
                return Err(CloudError::bad_request("member user ids must not be empty"));
            }
            if !targets.iter().any(|existing| existing == user_id) {
                targets.push(user_id.to_owned());
            }
        }
        if targets.is_empty() {
            return Err(CloudError::bad_request("at least one member is required"));
        }
        if targets.len() > 500 {
            return Err(CloudError::bad_request(
                "at most 500 members can be added per request",
            ));
        }
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        // Locking the conversation row serializes membership-limit checks so
        // concurrent join requests cannot both pass the maxMembers check.
        let (conversation_type, max_members): (String, i32) = tx
            .query_opt(
                "SELECT conversation_type, max_members FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 FOR UPDATE",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                ],
            )?
            .map(|row| (row.get(0), row.get(1)))
            .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        if conversation_type != "group" {
            return Err(CloudError::bad_request(
                "members can only be added to a group conversation",
            ));
        }
        if !matches!(actor_member.role.as_str(), "owner" | "admin") {
            return Err(CloudError::forbidden(
                "only the owner or an administrator can add members",
            ));
        }
        let current_joined: i64 = tx
            .query_one(
                "SELECT COUNT(*) FROM im_cloud_conversation_members \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND state = 'joined'",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                ],
            )?
            .get(0);
        // Resolve target existence/status and existing membership in two
        // set-based reads inside the transaction. The previous implementation
        // issued three statements per target plus a second pooled connection,
        // which could starve the pool and scaled linearly with batch size.
        let target_status_rows = tx.query(
            "SELECT user_id, status FROM im_cloud_users \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND user_id = ANY($5::text[])",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &targets,
            ],
        )?;
        let target_statuses: HashMap<String, String> = target_status_rows
            .iter()
            .map(|row| (row.get("user_id"), row.get("status")))
            .collect();
        for target in &targets {
            match target_statuses.get(target) {
                None => return Err(CloudError::not_found("application user not found")),
                Some(status) if status != "active" => {
                    return Err(CloudError::bad_request(format!(
                        "application user {target} is not active"
                    )));
                }
                Some(_) => {}
            }
        }
        let existing_rows = tx.query(
            "SELECT user_id, state FROM im_cloud_conversation_members \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND user_id = ANY($6::text[])",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &targets,
            ],
        )?;
        let joined_existing: HashSet<String> = existing_rows
            .iter()
            .filter(|row| row.get::<_, String>("state") == "joined")
            .map(|row| row.get("user_id"))
            .collect();
        let to_add: Vec<String> = targets
            .into_iter()
            .filter(|target| !joined_existing.contains(target))
            .collect();
        if current_joined + to_add.len() as i64 > i64::from(max_members) {
            return Err(CloudError::conflict(
                "adding these members would exceed the conversation member limit",
            ));
        }
        if !to_add.is_empty() {
            tx.execute(
                "INSERT INTO im_cloud_conversation_members \
                 (tenant_id, organization_id, application_id, environment, conversation_id, \
                  user_id, role, state, invited_by, joined_at) \
                 SELECT $1, $2, $3, $4, $5, added.user_id, 'member', 'joined', $7, NOW() \
                 FROM unnest($6::text[]) AS added(user_id) \
                 ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                              conversation_id, user_id) \
                 DO UPDATE SET state = 'joined', role = 'member', invited_by = EXCLUDED.invited_by, \
                     muted_until = NULL, joined_at = NOW(), updated_at = NOW()",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &to_add,
                    &actor.user_id,
                ],
            )?;
            tx.execute(
                "INSERT INTO im_cloud_read_cursors \
                 (tenant_id, organization_id, application_id, environment, conversation_id, \
                  user_id) \
                 SELECT $1, $2, $3, $4, $5, added.user_id \
                 FROM unnest($6::text[]) AS added(user_id) ON CONFLICT DO NOTHING",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &to_add,
                ],
            )?;
            append_user_events(
                &mut tx,
                &actor.app,
                &to_add,
                "conversation.member_joined",
                Some(&conversation_id),
                None,
                &json!({"conversationId": conversation_id, "invitedBy": actor.user_id}),
            )?;
        }
        sync_member_count(&mut tx, &actor.app, &conversation_id)?;
        let view = load_conversation_view(
            &mut tx,
            &actor.app,
            &conversation_id,
            Some(&actor.user_id),
        )?
        .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn remove_member_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        target_user_id: &str,
    ) -> Result<ConversationView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let target_user_id = normalize_user_id(target_user_id)?;
        if target_user_id == actor.user_id {
            return Err(CloudError::bad_request(
                "use leave or transfer ownership instead of removing yourself",
            ));
        }
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        lock_conversation(&mut tx, &actor.app, &conversation_id)?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        let target_member = joined_member(&mut tx, &actor.app, &conversation_id, &target_user_id)?;
        if target_member.role == "owner" {
            return Err(CloudError::forbidden(
                "the group owner cannot be removed; transfer ownership first",
            ));
        }
        match actor_member.role.as_str() {
            "owner" => {}
            "admin" if target_member.role == "member" => {}
            _ => {
                return Err(CloudError::forbidden(
                    "only the owner or an administrator can remove this member",
                ));
            }
        }
        tx.execute(
            "UPDATE im_cloud_conversation_members SET state = 'removed', updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND user_id = $6",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &target_user_id,
            ],
        )?;
        append_user_event(
            &mut tx,
            &actor.app,
            &target_user_id,
            "conversation.member_removed",
            Some(&conversation_id),
            None,
            &json!({
                "conversationId": conversation_id,
                "userId": target_user_id,
                "removedBy": actor.user_id
            }),
        )?;
        append_conversation_event(
            &mut tx,
            &actor.app,
            &conversation_id,
            "conversation.member_removed",
            &json!({
                "conversationId": conversation_id,
                "userId": target_user_id,
                "removedBy": actor.user_id
            }),
        )?;
        sync_member_count(&mut tx, &actor.app, &conversation_id)?;
        let view = load_conversation_view(
            &mut tx,
            &actor.app,
            &conversation_id,
            Some(&actor.user_id),
        )?
        .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn leave_conversation_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
    ) -> Result<(), CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let (conversation_type, member_count): (String, i32) = tx
            .query_opt(
                "SELECT conversation_type, member_count FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 \
                 FOR UPDATE",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                ],
            )?
            .map(|row| (row.get(0), row.get(1)))
            .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        if conversation_type == "group"
            && actor_member.role == "owner"
            && member_count > 1
        {
            return Err(CloudError::bad_request(
                "the group owner must transfer ownership or dissolve the group before leaving",
            ));
        }
        tx.execute(
            "UPDATE im_cloud_conversation_members SET state = 'left', updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND user_id = $6",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &actor.user_id,
            ],
        )?;
        tx.execute(
            "UPDATE im_cloud_conversations \
             SET member_count = (SELECT COUNT(*) FROM im_cloud_conversation_members \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND state = 'joined'), \
                 updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            &actor.app,
            &conversation_id,
            "conversation.member_left",
            &json!({"conversationId": conversation_id, "userId": actor.user_id}),
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn dissolve_conversation_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
    ) -> Result<(), CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let conversation_type: String = tx
            .query_opt(
                "SELECT conversation_type FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 FOR UPDATE",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                ],
            )?
            .map(|row| row.get::<_, String>(0))
            .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        if conversation_type != "group" {
            return Err(CloudError::bad_request(
                "only group conversations can be dissolved",
            ));
        }
        if actor_member.role != "owner" {
            return Err(CloudError::forbidden(
                "only the group owner can dissolve the group",
            ));
        }
        append_conversation_event(
            &mut tx,
            &actor.app,
            &conversation_id,
            "conversation.dissolved",
            &json!({"conversationId": conversation_id, "dissolvedBy": actor.user_id}),
        )?;
        tx.execute(
            "UPDATE im_cloud_conversations \
             SET status = 'dissolved', dissolved_at = NOW(), updated_at = NOW(), \
                 member_count = 0 \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
            ],
        )?;
        tx.execute(
            "UPDATE im_cloud_conversation_members SET state = 'left', updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND state = 'joined'",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn transfer_owner_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        request: &TransferOwnerRequest,
    ) -> Result<ConversationView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let new_owner = normalize_user_id(&request.new_owner_user_id)?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        lock_conversation(&mut tx, &actor.app, &conversation_id)?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        if actor_member.role != "owner" {
            return Err(CloudError::forbidden(
                "only the group owner can transfer ownership",
            ));
        }
        if new_owner == actor.user_id {
            return Err(CloudError::bad_request(
                "the new owner must be a different group member",
            ));
        }
        joined_member(&mut tx, &actor.app, &conversation_id, &new_owner)?;
        tx.execute(
            "UPDATE im_cloud_conversation_members SET role = 'member', updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND user_id = $6",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &actor.user_id,
            ],
        )?;
        tx.execute(
            "UPDATE im_cloud_conversation_members SET role = 'owner', updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND user_id = $6",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &new_owner,
            ],
        )?;
        tx.execute(
            "UPDATE im_cloud_conversations SET owner_user_id = $6, updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &new_owner,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            &actor.app,
            &conversation_id,
            "conversation.owner_transferred",
            &json!({"conversationId": conversation_id, "newOwnerUserId": new_owner}),
        )?;
        let view = load_conversation_view(
            &mut tx,
            &actor.app,
            &conversation_id,
            Some(&actor.user_id),
        )?
        .ok_or_else(|| CloudError::not_found("conversation not found"))?;
        tx.commit()?;
        Ok(view)
    }

    pub fn update_member_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        target_user_id: &str,
        request: &UpdateMemberRequest,
    ) -> Result<ConversationMemberView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let target_user_id = normalize_user_id(target_user_id)?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        lock_conversation(&mut tx, &actor.app, &conversation_id)?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        let target = joined_member(&mut tx, &actor.app, &conversation_id, &target_user_id)?;
        let is_admin = matches!(actor_member.role.as_str(), "owner" | "admin");
        if target.role == "owner" && target_user_id != actor.user_id {
            return Err(CloudError::forbidden("the group owner cannot be modified"));
        }
        let role = match request.role.as_deref() {
            Some("admin" | "member") => {
                if actor_member.role != "owner" {
                    return Err(CloudError::forbidden(
                        "only the group owner can change member roles",
                    ));
                }
                if target.role == "owner" {
                    return Err(CloudError::bad_request(
                        "use transfer ownership to change the group owner",
                    ));
                }
                Some(request.role.clone().unwrap_or_default())
            }
            Some(_) => {
                return Err(CloudError::bad_request(
                    "role must be admin or member; use transfer ownership for the owner",
                ));
            }
            None => None,
        };
        let nickname = match &request.nickname {
            Some(value) => {
                if target_user_id != actor.user_id && !is_admin {
                    return Err(CloudError::forbidden(
                        "only the owner or an administrator can change another member's nickname",
                    ));
                }
                if value.chars().count() > 128 || value.chars().any(char::is_control) {
                    return Err(CloudError::bad_request(
                        "nickname must be at most 128 characters without control characters",
                    ));
                }
                Some(value.trim().to_owned())
            }
            None => None,
        };
        if request.muted_until.is_some() && !is_admin {
            return Err(CloudError::forbidden(
                "only the owner or an administrator can mute a member",
            ));
        }
        let row = tx
            .query_one(
                "UPDATE im_cloud_conversation_members \
                 SET role = COALESCE($7, role), nickname = COALESCE($8, nickname), \
                     muted_until = COALESCE($9, muted_until), updated_at = NOW() \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND user_id = $6 \
                 RETURNING conversation_id, user_id, role, state, nickname, muted_until, joined_at",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &target_user_id,
                    &role.as_deref(),
                    &nickname.as_deref(),
                    &request.muted_until,
                ],
            )?;
        let view = member_from_row(&row);
        let mut recipients = vec![target_user_id.clone()];
        if actor.user_id != target_user_id {
            recipients.push(actor.user_id.clone());
        }
        append_user_events(
            &mut tx,
            &actor.app,
            &recipients,
            "conversation.member_updated",
            Some(&conversation_id),
            None,
            &json!({
                "conversationId": conversation_id,
                "userId": target_user_id,
                "updatedBy": actor.user_id,
                "role": view.role.clone(),
                "nickname": view.nickname.clone(),
                "mutedUntil": view
                    .muted_until
                    .as_ref()
                    .map(|value| value.to_rfc3339()),
            }),
        )?;
        tx.commit()?;
        Ok(view)
    }

    // -- conversation preferences ----------------------------------------

    pub fn set_conversation_preferences_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        request: &ConversationPreferencesRequest,
    ) -> Result<ConversationPreferencesView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        let row = tx.query_one(
            "INSERT INTO im_cloud_conversation_preferences \
             (tenant_id, organization_id, application_id, environment, conversation_id, user_id, \
              pinned, muted, hidden) \
             VALUES ($1, $2, $3, $4, $5, $6, COALESCE($7, FALSE), COALESCE($8, FALSE), \
                     COALESCE($9, FALSE)) \
             ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                          conversation_id, user_id) \
             DO UPDATE SET pinned = COALESCE($7, im_cloud_conversation_preferences.pinned), \
                 muted = COALESCE($8, im_cloud_conversation_preferences.muted), \
                 hidden = COALESCE($9, im_cloud_conversation_preferences.hidden), \
                 updated_at = NOW() \
             RETURNING pinned, muted, hidden",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &actor.user_id,
                &request.pinned,
                &request.muted,
                &request.hidden,
            ],
        )?;
        let view = ConversationPreferencesView {
            conversation_id: conversation_id.clone(),
            pinned: row.get(0),
            muted: row.get(1),
            hidden: row.get(2),
        };
        append_user_event(
            &mut tx,
            &actor.app,
            &actor.user_id,
            "conversation.preferences_updated",
            Some(&conversation_id),
            None,
            &json!({
                "conversationId": conversation_id,
                "pinned": view.pinned,
                "muted": view.muted,
                "hidden": view.hidden,
            }),
        )?;
        tx.commit()?;
        Ok(view)
    }

    // -- messages ---------------------------------------------------------

    /// Sends a message into an application conversation. `sender_kind` is
    /// `user` (requires a joined member) or `system` (requires an active
    /// conversation only). Client idempotency is enforced by the unique
    /// client message key; a retry returns the original message.
    fn send_message_inner_sync(
        &self,
        app: &AppScope,
        conversation_id: &str,
        sender_kind: &str,
        sender_user_id: Option<&str>,
        request: &SendMessageRequest,
        require_membership: bool,
    ) -> Result<MessageView, CloudError> {
        validate_app_scope(app)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let message_type = normalize_token(&request.message_type, 64, "message type")?;
        let mut payload = normalize_object(request.payload.clone(), "message payload")?;
        let payload_bytes = serde_json::to_vec(&payload)
            .map_err(|error| CloudError::internal(format!("message payload encode failed: {error}")))?;
        if payload_bytes.len() > MAX_MESSAGE_PAYLOAD_BYTES {
            return Err(CloudError::bad_request(
                "message payload exceeds the maximum size",
            ));
        }
        let reply_to = match request.reply_to_message_id.as_deref().map(str::trim) {
            Some("") | None => None,
            Some(value) => Some(normalize_resource_id(value, "reply message")?),
        };
        let client_msg_id = match request.client_msg_id.as_deref().map(str::trim) {
            Some("") | None => None,
            Some(value) => {
                if value.chars().count() > 128 || value.chars().any(char::is_control) {
                    return Err(CloudError::bad_request(
                        "client message id must be at most 128 characters without control characters",
                    ));
                }
                Some(value.to_owned())
            }
        };
        let sender_user_id = match sender_kind {
            "user" => Some(normalize_user_id(
                sender_user_id.unwrap_or_default(),
            )?),
            "system" => None,
            _ => {
                return Err(CloudError::bad_request(
                    "sender kind must be user or system",
                ));
            }
        };
        let sender_user_id_for_key = sender_user_id.clone().unwrap_or_default();

        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        // Lock the conversation row for the whole send. This serializes sends
        // (and idempotent clientMsgId retries) within one conversation,
        // prevents a message from committing after a concurrent dissolve, and
        // matches the lock order used by membership mutations (conversation
        // row before member/counter rows), avoiding deadlocks.
        let conversation_status: Option<String> = tx
            .query_opt(
                "SELECT status FROM im_cloud_conversations \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 FOR UPDATE",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &conversation_id,
                ],
            )?
            .map(|row| row.get(0));
        match conversation_status.as_deref() {
            Some("active") => {}
            Some(_) => {
                return Err(CloudError::conflict(
                    "the conversation is not active",
                ));
            }
            None => return Err(CloudError::not_found("conversation not found")),
        }
        if let Some(reply_to_id) = &reply_to {
            // A reply must reference an existing message in the same scoped
            // conversation; otherwise the history exposes a dangling
            // replyToMessageId that no client can resolve.
            let reply_exists = tx
                .query_opt(
                    "SELECT 1 FROM im_cloud_messages \
                     WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                       AND environment = $4 AND conversation_id = $5 AND message_id = $6",
                    &[
                        &app.tenant_id,
                        &app.organization_id,
                        &app.application_id,
                        &app.environment,
                        &conversation_id,
                        reply_to_id,
                    ],
                )?
                .is_some();
            if !reply_exists {
                return Err(CloudError::bad_request(
                    "replyToMessageId must reference a message in this conversation",
                ));
            }
        }
        if let Some(sender_user_id) = &sender_user_id {
            if require_membership {
                let member =
                    joined_member(&mut tx, app, &conversation_id, sender_user_id)?;
                if let Some(muted_until) = member.muted_until
                    && muted_until > Utc::now()
                {
                    return Err(CloudError::forbidden(
                        "the member is muted in this conversation",
                    ));
                }
            } else {
                // Read the sender status inside the same transaction/connection
                // instead of checking out a second pooled connection while the
                // send transaction is open.
                let sender_status: Option<String> = tx
                    .query_opt(
                        "SELECT status FROM im_cloud_users \
                         WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                           AND environment = $4 AND user_id = $5",
                        &[
                            &app.tenant_id,
                            &app.organization_id,
                            &app.application_id,
                            &app.environment,
                            &sender_user_id,
                        ],
                    )?
                    .map(|row| row.get(0));
                match sender_status.as_deref() {
                    Some("active") => {}
                    Some(_) => {
                        return Err(CloudError::forbidden(
                            "the sender application user is not active",
                        ));
                    }
                    None => {
                        return Err(CloudError::not_found("application user not found"));
                    }
                }
            }
        }
        if let Some(client_msg_id) = &client_msg_id {
            let existing = tx
                .query_opt(
                    &format!(
                        "SELECT {DETAIL_MESSAGE_COLUMNS} FROM im_cloud_messages AS m \
                         {MESSAGE_DETAIL_JOIN} \
                         WHERE m.tenant_id = $1 AND m.organization_id = $2 \
                           AND m.application_id = $3 AND m.environment = $4 \
                           AND m.conversation_id = $5 AND m.sender_kind = $6 \
                           AND m.sender_user_id = $7 AND m.client_msg_id = $8 \
                         ORDER BY m.message_seq ASC LIMIT 1"
                    ),
                    &[
                        &app.tenant_id,
                        &app.organization_id,
                        &app.application_id,
                        &app.environment,
                        &conversation_id,
                        &sender_kind,
                        &sender_user_id_for_key,
                        &client_msg_id.as_str(),
                    ],
                )?;
            if let Some(row) = existing {
                return Ok(message_from_row(&row));
            }
        }
        let moderation_content = cloud_moderation_content(&payload);
        let moderation = self.moderate_message(&ModerationRequest {
            tenant_id: app.tenant_id.clone(),
            organization_id: app.organization_id.clone(),
            conversation_id: conversation_id.clone(),
            sender_kind: sender_kind.to_owned(),
            sender_id: sender_user_id
                .clone()
                .unwrap_or_else(|| "system".to_owned()),
            message_type: message_type.clone(),
            content: moderation_content,
            client_message_id: client_msg_id.clone(),
        })?;
        match moderation.action {
            ModerationAction::Block => {
                return Err(CloudError::forbidden(format!(
                    "message blocked by moderation: {}",
                    moderation
                        .reason_code
                        .as_deref()
                        .unwrap_or("content_policy")
                )));
            }
            ModerationAction::Redact => {
                if let Some(sanitized) = moderation.sanitized_content.as_ref() {
                    payload = match payload {
                        Value::Object(mut object) => {
                            object.insert("text".to_owned(), Value::String(sanitized.clone()));
                            Value::Object(object)
                        }
                        _ => json!({"text": sanitized}),
                    };
                }
            }
            ModerationAction::Allow => {}
        }
        // Allocate the next per-conversation sequence atomically in one
        // statement; the row lock is held until transaction commit, preserving
        // strict per-conversation ordering across replicas.
        let message_seq: i64 = tx
            .query_one(
                "INSERT INTO im_cloud_conversation_counters \
                 (tenant_id, organization_id, application_id, environment, conversation_id, \
                  last_seq) \
                 VALUES ($1, $2, $3, $4, $5, 1) \
                 ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                              conversation_id) \
                 DO UPDATE SET last_seq = im_cloud_conversation_counters.last_seq + 1, \
                     updated_at = NOW() \
                 RETURNING last_seq",
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &conversation_id,
                ],
            )?
            .get(0);
        let message_id = new_id("imm", 24);
        let summary = message_summary(&payload, &message_type);
        // Insert the message, dual-write its payload detail row, update the
        // conversation summary, and return the inserted view in one statement.
        let row = tx.query_one(
            "WITH inserted AS ( \
             INSERT INTO im_cloud_messages \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              message_seq, message_id, sender_kind, sender_user_id, client_msg_id, message_type, \
              payload_json, reply_to_message_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13) \
             RETURNING tenant_id, organization_id, application_id, environment, conversation_id, \
               message_seq, message_id, sender_kind, sender_user_id, client_msg_id, message_type, \
               payload_json, reply_to_message_id, status, created_at, updated_at, edited_at, \
               recalled_at), \
             detail AS ( \
             INSERT INTO im_cloud_messages_detail \
             (tenant_id, organization_id, application_id, environment, conversation_id, \
              message_seq, payload_json) \
             SELECT tenant_id, organization_id, application_id, environment, conversation_id, \
               message_seq, payload_json FROM inserted \
             WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2 \
             RETURNING tenant_id), \
             conversation_update AS ( \
             UPDATE im_cloud_conversations AS current_conversation \
             SET last_message_id = inserted.message_id, \
                 last_message_seq = inserted.message_seq, \
                 last_message_at = NOW(), \
                 last_message_summary = $14, \
                 updated_at = NOW() \
             FROM inserted \
             WHERE current_conversation.tenant_id = $1 \
               AND current_conversation.organization_id = $2 \
               AND current_conversation.application_id = $3 \
               AND current_conversation.environment = $4 \
               AND current_conversation.conversation_id = inserted.conversation_id \
             RETURNING current_conversation.conversation_id) \
             SELECT inserted.conversation_id, inserted.message_seq, inserted.message_id, \
                    inserted.sender_kind, inserted.sender_user_id, inserted.client_msg_id, \
                    inserted.message_type, inserted.payload_json, \
                    inserted.reply_to_message_id, inserted.status, inserted.created_at, \
                    inserted.updated_at, inserted.edited_at, inserted.recalled_at \
             FROM inserted \
             WHERE EXISTS (SELECT 1 FROM detail) \
               AND EXISTS (SELECT 1 FROM conversation_update)",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &message_seq,
                &message_id,
                &sender_kind,
                &sender_user_id_for_key,
                &client_msg_id,
                &message_type,
                &payload,
                &reply_to,
                &summary,
            ],
        )?;
        let event_payload = json!({
            "conversationId": conversation_id,
            "messageId": message_id,
            "messageSeq": message_seq.to_string(),
            "senderKind": sender_kind,
            "senderUserId": sender_user_id_for_key,
            "messageType": message_type,
            "replyToMessageId": reply_to,
        });
        append_conversation_event(
            &mut tx,
            app,
            &conversation_id,
            "message.created",
            &event_payload,
        )?;
        crate::metering::record_usage(&mut tx, app, "message_accepted", 1)?;
        tx.commit()?;
        Ok(message_from_row(&row))
    }

    /// Sends a message on behalf of an authenticated application user. The
    /// sender must be an active joined member of the conversation.
    pub fn send_message_sync(
        &self,
        app: &AppScope,
        conversation_id: &str,
        sender_kind: &str,
        sender_user_id: Option<&str>,
        request: &SendMessageRequest,
    ) -> Result<MessageView, CloudError> {
        self.send_message_inner_sync(
            app,
            conversation_id,
            sender_kind,
            sender_user_id,
            request,
            true,
        )
    }

    /// Sends a message from the trusted application back end (`system` or a
    /// named application user). The conversation must be active and a named
    /// user must exist and be active; no conversation membership is required.
    pub fn send_message_as_app_sync(
        &self,
        app: &AppScope,
        conversation_id: &str,
        sender_kind: &str,
        sender_user_id: Option<&str>,
        request: &SendMessageRequest,
    ) -> Result<MessageView, CloudError> {
        self.send_message_inner_sync(
            app,
            conversation_id,
            sender_kind,
            sender_user_id,
            request,
            false,
        )
    }

    pub fn get_message_sync(
        &self,
        app: &AppScope,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<MessageView, CloudError> {
        validate_app_scope(app)?;
        let mut client = self.connection()?;
        let row = client
            .query_opt(
                &format!(
                    "SELECT {DETAIL_MESSAGE_COLUMNS} FROM im_cloud_messages AS m \
                     {MESSAGE_DETAIL_JOIN} \
                     WHERE m.tenant_id = $1 AND m.organization_id = $2 \
                       AND m.application_id = $3 AND m.environment = $4 \
                       AND m.conversation_id = $5 AND m.message_id = $6"
                ),
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &conversation_id,
                    &message_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("message not found"))?;
        Ok(message_from_row(&row))
    }

    fn list_messages_inner_sync(
        &self,
        app: &AppScope,
        conversation_id: &str,
        actor_user_id: Option<&str>,
        limit: i64,
        before_seq: Option<i64>,
        after_seq: Option<i64>,
    ) -> Result<MessagePageView, CloudError> {
        validate_app_scope(app)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let limit = normalize_limit(limit, 30, 100)?;
        let fetch_limit = limit + 1;
        if before_seq.is_some() && after_seq.is_some() {
            return Err(CloudError::bad_request(
                "beforeSeq and afterSeq cannot be combined",
            ));
        }
        let mut client = self.connection()?;
        let rows = if let Some(after_seq) = after_seq {
            client.query(
                &format!(
                    "SELECT {DETAIL_MESSAGE_COLUMNS} FROM im_cloud_messages AS m \
                     {MESSAGE_DETAIL_JOIN} \
                     WHERE m.tenant_id = $1 AND m.organization_id = $2 \
                       AND m.application_id = $3 AND m.environment = $4 \
                       AND m.conversation_id = $5 AND m.message_seq > $6 \
                       AND ($8::text IS NULL OR EXISTS ( \
                           SELECT 1 FROM im_cloud_conversation_members AS viewer_member \
                           WHERE viewer_member.tenant_id = m.tenant_id \
                             AND viewer_member.organization_id = m.organization_id \
                             AND viewer_member.application_id = m.application_id \
                             AND viewer_member.environment = m.environment \
                             AND viewer_member.conversation_id = m.conversation_id \
                             AND viewer_member.user_id = $8 AND viewer_member.state = 'joined' \
                       )) \
                     ORDER BY m.message_seq ASC LIMIT $7"
                ),
                &[
                    &app.tenant_id,
                    &app.organization_id,
                    &app.application_id,
                    &app.environment,
                    &conversation_id,
                    &after_seq,
                    &fetch_limit,
                    &actor_user_id,
                ],
            )?
        } else {
            match before_seq {
                Some(before_seq) => client.query(
                    &format!(
                        "SELECT {DETAIL_MESSAGE_COLUMNS} FROM im_cloud_messages AS m \
                         {MESSAGE_DETAIL_JOIN} \
                         WHERE m.tenant_id = $1 AND m.organization_id = $2 \
                           AND m.application_id = $3 AND m.environment = $4 \
                           AND m.conversation_id = $5 AND m.message_seq < $6 \
                           AND ($8::text IS NULL OR EXISTS ( \
                               SELECT 1 FROM im_cloud_conversation_members AS viewer_member \
                               WHERE viewer_member.tenant_id = m.tenant_id \
                                 AND viewer_member.organization_id = m.organization_id \
                                 AND viewer_member.application_id = m.application_id \
                                 AND viewer_member.environment = m.environment \
                                 AND viewer_member.conversation_id = m.conversation_id \
                                 AND viewer_member.user_id = $8 AND viewer_member.state = 'joined' \
                           )) \
                         ORDER BY m.message_seq DESC LIMIT $7"
                    ),
                    &[
                        &app.tenant_id,
                        &app.organization_id,
                        &app.application_id,
                        &app.environment,
                        &conversation_id,
                        &before_seq,
                        &fetch_limit,
                        &actor_user_id,
                    ],
                )?,
                None => client.query(
                    &format!(
                        "SELECT {DETAIL_MESSAGE_COLUMNS} FROM im_cloud_messages AS m \
                         {MESSAGE_DETAIL_JOIN} \
                         WHERE m.tenant_id = $1 AND m.organization_id = $2 \
                           AND m.application_id = $3 AND m.environment = $4 \
                           AND m.conversation_id = $5 \
                           AND ($7::text IS NULL OR EXISTS ( \
                               SELECT 1 FROM im_cloud_conversation_members AS viewer_member \
                               WHERE viewer_member.tenant_id = m.tenant_id \
                                 AND viewer_member.organization_id = m.organization_id \
                                 AND viewer_member.application_id = m.application_id \
                                 AND viewer_member.environment = m.environment \
                                 AND viewer_member.conversation_id = m.conversation_id \
                                 AND viewer_member.user_id = $7 AND viewer_member.state = 'joined' \
                           )) \
                         ORDER BY m.message_seq DESC LIMIT $6"
                    ),
                    &[
                        &app.tenant_id,
                        &app.organization_id,
                        &app.application_id,
                        &app.environment,
                        &conversation_id,
                        &fetch_limit,
                        &actor_user_id,
                    ],
                )?,
            }
        };
        if rows.is_empty()
            && let Some(viewer_user_id) = actor_user_id
        {
            joined_member(&mut *client, app, &conversation_id, viewer_user_id)?;
        }
        let has_more = rows.len() as i64 > limit;
        let mut items: Vec<MessageView> = rows
            .iter()
            .take(limit as usize)
            .map(message_from_row)
            .collect();
        if after_seq.is_none() {
            items.reverse();
        }
        let next_cursor = if after_seq.is_some() {
            items.last().map(|message| message.message_seq.clone())
        } else {
            items.first().map(|message| message.message_seq.clone())
        };
        let next_after_seq = items
            .last()
            .map(|message| message.message_seq.clone());
        Ok(MessagePageView {
            items,
            page_info: PageInfo::cursor(has_more, next_cursor),
            next_after_seq,
        })
    }

    /// Application-user history: the caller must be a joined member.
    pub fn list_messages_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        limit: i64,
        before_seq: Option<i64>,
        after_seq: Option<i64>,
    ) -> Result<MessagePageView, CloudError> {
        validate_user_scope(actor)?;
        self.list_messages_inner_sync(
            &actor.app,
            conversation_id,
            Some(&actor.user_id),
            limit,
            before_seq,
            after_seq,
        )
    }

    /// Server-side history read (no user membership requirement).
    pub fn list_messages_for_app_sync(
        &self,
        app: &AppScope,
        conversation_id: &str,
        limit: i64,
        before_seq: Option<i64>,
        after_seq: Option<i64>,
    ) -> Result<MessagePageView, CloudError> {
        validate_app_scope(app)?;
        self.list_messages_inner_sync(app, conversation_id, None, limit, before_seq, after_seq)
    }

    /// Edits the content of a message. Only the original human sender may edit,
    /// and only inside the edit window; the message type is immutable.
    pub fn edit_message_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        message_id: &str,
        request: &EditMessageRequest,
    ) -> Result<MessageView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let message_id = normalize_resource_id(message_id, "message")?;
        let payload = normalize_object(request.payload.clone(), "message payload")?;
        if request.payload.is_none() {
            return Err(CloudError::bad_request(
                "message payload is required when editing a message",
            ));
        }
        let payload_bytes = serde_json::to_vec(&payload)
            .map_err(|error| CloudError::internal(format!("message payload encode failed: {error}")))?;
        if payload_bytes.len() > MAX_MESSAGE_PAYLOAD_BYTES {
            return Err(CloudError::bad_request(
                "message payload exceeds the maximum size",
            ));
        }
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        let row = tx
            .query_opt(
                &format!(
                    "SELECT {MESSAGE_COLUMNS} FROM im_cloud_messages \
                     WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                       AND environment = $4 AND conversation_id = $5 AND message_id = $6 \
                     FOR UPDATE"
                ),
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &message_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("message not found"))?;
        let message = message_from_row(&row);
        if message.status == "recalled" || message.status == "deleted" {
            return Err(CloudError::conflict(
                "a recalled or deleted message cannot be edited",
            ));
        }
        if message.sender_kind != "user" || message.sender_user_id != actor.user_id {
            return Err(CloudError::forbidden(
                "only the original sender can edit this message",
            ));
        }
        if let Some(requested_type) = request.message_type.as_deref() {
            let requested_type = normalize_token(requested_type, 64, "message type")?;
            if requested_type != message.message_type {
                return Err(CloudError::bad_request(
                    "message type cannot be changed by an edit",
                ));
            }
        }
        let created_at: DateTime<Utc> = row.get("created_at");
        if created_at + Duration::seconds(MESSAGE_EDIT_WINDOW_SECONDS) < Utc::now() {
            return Err(CloudError::forbidden(
                "the message edit window has elapsed",
            ));
        }
        let updated_row = tx
            .query_opt(
                "WITH updated AS ( \
                 UPDATE im_cloud_messages \
                 SET payload_json = $7, status = 'edited', edited_at = NOW(), updated_at = NOW() \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND message_id = $6 \
                 RETURNING tenant_id, organization_id, application_id, environment, \
                   conversation_id, message_seq, message_id, sender_kind, sender_user_id, \
                   client_msg_id, message_type, payload_json, reply_to_message_id, status, \
                   created_at, updated_at, edited_at, recalled_at), \
                 detail AS ( \
                 INSERT INTO im_cloud_messages_detail \
                 (tenant_id, organization_id, application_id, environment, conversation_id, \
                  message_seq, payload_json) \
                 SELECT tenant_id, organization_id, application_id, environment, conversation_id, \
                   message_seq, payload_json FROM updated \
                 WHERE updated.tenant_id = $1 AND updated.organization_id = $2 \
                 ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                              conversation_id, message_seq) \
                 DO UPDATE SET payload_json = EXCLUDED.payload_json, updated_at = NOW() \
                 RETURNING tenant_id) \
                 SELECT updated.conversation_id, updated.message_seq, updated.message_id, \
                        updated.sender_kind, updated.sender_user_id, updated.client_msg_id, \
                        updated.message_type, updated.payload_json, \
                        updated.reply_to_message_id, updated.status, updated.created_at, \
                        updated.updated_at, updated.edited_at, updated.recalled_at \
                 FROM updated \
                 WHERE EXISTS (SELECT 1 FROM detail)",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &message_id,
                    &payload,
                ],
            )?
            .ok_or_else(|| {
                CloudError::conflict("the message changed before it could be edited")
            })?;
        let edited_summary = message_summary(&payload, &message.message_type);
        // Keep the inbox preview consistent when the edited message is the
        // conversation's latest message.
        tx.execute(
            "UPDATE im_cloud_conversations \
             SET last_message_summary = $6, updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND last_message_id = $7",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &edited_summary,
                &message_id,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            &actor.app,
            &conversation_id,
            "message.edited",
            &json!({
                "conversationId": conversation_id,
                "messageId": message_id,
                "editedBy": actor.user_id,
                "messageSeq": message.message_seq,
            }),
        )?;
        tx.commit()?;
        Ok(message_from_row(&updated_row))
    }

    pub fn recall_message_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<MessageView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let message_id = normalize_resource_id(message_id, "message")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        let actor_member = joined_member(&mut tx, &actor.app, &conversation_id, &actor.user_id)?;
        let row = tx
            .query_opt(
                &format!(
                    "SELECT {DETAIL_MESSAGE_COLUMNS} FROM im_cloud_messages AS m \
                     {MESSAGE_DETAIL_JOIN} \
                     WHERE m.tenant_id = $1 AND m.organization_id = $2 \
                       AND m.application_id = $3 AND m.environment = $4 \
                       AND m.conversation_id = $5 AND m.message_id = $6 \
                     FOR UPDATE OF m"
                ),
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &message_id,
                ],
            )?
            .ok_or_else(|| CloudError::not_found("message not found"))?;
        let message = message_from_row(&row);
        let is_admin = matches!(actor_member.role.as_str(), "owner" | "admin");
        let is_sender = message.sender_kind == "user" && message.sender_user_id == actor.user_id;
        // Authorize before the idempotent-recall early return so an unrelated
        // member cannot receive a success response for an already recalled
        // message they are not allowed to recall.
        if !is_admin && !is_sender {
            return Err(CloudError::forbidden(
                "only the sender or a group administrator can recall this message",
            ));
        }
        if message.status == "recalled" {
            tx.commit()?;
            return Ok(message);
        }
        if !is_admin {
            let created_at: DateTime<Utc> = row.get("created_at");
            if created_at + Duration::seconds(MESSAGE_RECALL_WINDOW_SECONDS) < Utc::now() {
                return Err(CloudError::forbidden(
                    "the message recall window has elapsed",
                ));
            }
        }
        let recalled_row = tx
            .query_opt(
                "UPDATE im_cloud_messages \
                 SET status = 'recalled', recalled_at = NOW(), recalled_by = $7, updated_at = NOW() \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND message_id = $6 \
                 RETURNING conversation_id, message_seq, message_id, sender_kind, \
                   sender_user_id, client_msg_id, message_type, payload_json, \
                   reply_to_message_id, status, created_at, updated_at, edited_at, recalled_at",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &message_id,
                    &actor.user_id,
                ],
            )?
            .ok_or_else(|| {
                CloudError::conflict("the message changed before it could be recalled")
            })?;
        // Recalled payload must not survive in any conversation view: clear
        // the inbox preview when the recalled message was the latest one.
        tx.execute(
            "UPDATE im_cloud_conversations \
             SET last_message_summary = NULL, updated_at = NOW() \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND last_message_id = $6",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &message_id,
            ],
        )?;
        append_conversation_event(
            &mut tx,
            &actor.app,
            &conversation_id,
            "message.recalled",
            &json!({"conversationId": conversation_id, "messageId": message_id, "recalledBy": actor.user_id}),
        )?;
        tx.commit()?;
        Ok(message_from_row(&recalled_row))
    }

    pub fn mark_read_sync(
        &self,
        actor: &UserScope,
        conversation_id: &str,
        request: &MarkReadRequest,
    ) -> Result<ReadCursorView, CloudError> {
        validate_user_scope(actor)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let requested_seq = parse_seq(&request.read_seq, "readSeq")?;
        let mut client = self.connection()?;
        let mut tx = client.transaction()?;
        // Resolve joined membership and the conversation sequence bound in one
        // scoped query, preserving the forbidden response for non-members.
        let last_seq: i64 = tx
            .query_opt(
                "SELECT conversation_row.last_message_seq \
                 FROM im_cloud_conversations AS conversation_row \
                 INNER JOIN im_cloud_conversation_members AS member \
                   ON member.tenant_id = conversation_row.tenant_id \
                  AND member.organization_id = conversation_row.organization_id \
                  AND member.application_id = conversation_row.application_id \
                  AND member.environment = conversation_row.environment \
                  AND member.conversation_id = conversation_row.conversation_id \
                 WHERE conversation_row.tenant_id = $1 \
                   AND conversation_row.organization_id = $2 \
                   AND conversation_row.application_id = $3 \
                   AND conversation_row.environment = $4 \
                   AND conversation_row.conversation_id = $5 \
                   AND member.user_id = $6 AND member.state = 'joined'",
                &[
                    &actor.app.tenant_id,
                    &actor.app.organization_id,
                    &actor.app.application_id,
                    &actor.app.environment,
                    &conversation_id,
                    &actor.user_id,
                ],
            )?
            .map(|row| row.get(0))
            .ok_or_else(|| {
                CloudError::forbidden("the user is not a member of this conversation")
            })?;
        let effective_seq = requested_seq.min(last_seq);
        // Only advance when the cursor actually moves. Repeated mark-read calls
        // at the same (or an older) sequence are common from multi-device
        // clients and must not append duplicate sync events that every device
        // would then page through.
        let advanced = tx.query_opt(
            "INSERT INTO im_cloud_read_cursors \
             (tenant_id, organization_id, application_id, environment, conversation_id, user_id, \
              read_seq) VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                          conversation_id, user_id) \
             DO UPDATE SET read_seq = EXCLUDED.read_seq, updated_at = NOW() \
             WHERE im_cloud_read_cursors.read_seq < EXCLUDED.read_seq \
             RETURNING read_seq, updated_at",
            &[
                &actor.app.tenant_id,
                &actor.app.organization_id,
                &actor.app.application_id,
                &actor.app.environment,
                &conversation_id,
                &actor.user_id,
                &effective_seq,
            ],
        )?;
        let (read_seq, updated_at): (i64, DateTime<Utc>) = match advanced {
            Some(row) => {
                let read_seq: i64 = row.get(0);
                let updated_at: DateTime<Utc> = row.get(1);
                append_user_event(
                    &mut tx,
                    &actor.app,
                    &actor.user_id,
                    "conversation.read",
                    Some(&conversation_id),
                    None,
                    &json!({
                        "conversationId": conversation_id,
                        "readSeq": read_seq.to_string(),
                    }),
                )?;
                (read_seq, updated_at)
            }
            None => {
                let row = tx.query_one(
                    "SELECT read_seq, updated_at FROM im_cloud_read_cursors \
                     WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                       AND environment = $4 AND conversation_id = $5 AND user_id = $6",
                    &[
                        &actor.app.tenant_id,
                        &actor.app.organization_id,
                        &actor.app.application_id,
                        &actor.app.environment,
                        &conversation_id,
                        &actor.user_id,
                    ],
                )?;
                (row.get(0), row.get(1))
            }
        };
        tx.commit()?;
        Ok(ReadCursorView {
            conversation_id,
            user_id: actor.user_id.clone(),
            read_seq: read_seq.to_string(),
            updated_at,
        })
    }

    pub fn list_sync_events_sync(
        &self,
        user: &UserScope,
        since: i64,
        limit: i64,
    ) -> Result<SyncEventPageView, CloudError> {
        validate_user_scope(user)?;
        let since = since.max(0);
        let limit = normalize_limit(limit, 100, 500)?;
        let fetch_limit = limit + 1;
        let mut client = self.connection()?;
        let rows = client.query(
            "SELECT e.event_seq, e.event_type, e.conversation_id, e.message_id, \
                    d.payload_json AS payload_json, e.created_at \
             FROM im_cloud_user_events AS e \
             INNER JOIN im_cloud_user_events_detail AS d \
               ON d.tenant_id = e.tenant_id AND d.organization_id = e.organization_id \
              AND d.application_id = e.application_id AND d.environment = e.environment \
              AND d.user_id = e.user_id AND d.event_seq = e.event_seq \
             WHERE e.tenant_id = $1 AND e.organization_id = $2 AND e.application_id = $3 \
               AND e.environment = $4 AND e.user_id = $5 AND e.event_seq > $6 \
             ORDER BY e.event_seq ASC LIMIT $7",
            &[
                &user.app.tenant_id,
                &user.app.organization_id,
                &user.app.application_id,
                &user.app.environment,
                &user.user_id,
                &since,
                &fetch_limit,
            ],
        )?;
        let has_more = rows.len() as i64 > limit;
        let items: Vec<SyncEventView> = rows
            .iter()
            .take(limit as usize)
            .map(|row| SyncEventView {
                event_seq: row.get::<_, i64>("event_seq").to_string(),
                event_type: row.get("event_type"),
                conversation_id: row.get("conversation_id"),
                message_id: row.get("message_id"),
                payload: row.get("payload_json"),
                created_at: row.get("created_at"),
            })
            .collect();
        let next_cursor = items
            .last()
            .map(|event| event.event_seq.clone())
            .unwrap_or_else(|| since.to_string());
        Ok(SyncEventPageView {
            items,
            page_info: PageInfo::cursor(has_more, Some(next_cursor)),
        })
    }

    // -- server-side app-scoped lookups ----------------------------------

    /// Server-side conversation read (no user membership requirement).
    pub fn get_conversation_for_app_sync(
        &self,
        app: &AppScope,
        conversation_id: &str,
    ) -> Result<ConversationView, CloudError> {
        validate_app_scope(app)?;
        let conversation_id = normalize_resource_id(conversation_id, "conversation")?;
        let mut client = self.connection()?;
        load_conversation_view(&mut *client, app, &conversation_id, None)?
            .ok_or_else(|| CloudError::not_found("conversation not found"))
    }
}

// ---------------------------------------------------------------------------
// Row mapping and shared helpers
// ---------------------------------------------------------------------------

fn message_summary(payload: &Value, message_type: &str) -> String {
    payload
        .get("text")
        .and_then(Value::as_str)
        .map(|text| text.chars().take(120).collect::<String>())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| message_type.to_owned())
}

fn message_from_row(row: &postgres::Row) -> MessageView {
    let status: String = row.get("status");
    let payload: Value = row.get("payload_json");
    MessageView {
        conversation_id: row.get("conversation_id"),
        message_id: row.get("message_id"),
        message_seq: row.get::<_, i64>("message_seq").to_string(),
        sender_kind: row.get("sender_kind"),
        sender_user_id: row.get("sender_user_id"),
        client_msg_id: row.get("client_msg_id"),
        message_type: row.get("message_type"),
        payload: if matches!(status.as_str(), "recalled" | "deleted") {
            json!({})
        } else {
            payload
        },
        reply_to_message_id: row.get("reply_to_message_id"),
        status,
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        edited_at: row.get("edited_at"),
        recalled_at: row.get("recalled_at"),
    }
}

fn member_from_row(row: &postgres::Row) -> ConversationMemberView {
    ConversationMemberView {
        conversation_id: row.get("conversation_id"),
        user_id: row.get("user_id"),
        role: row.get("role"),
        state: row.get("state"),
        nickname: row.get("nickname"),
        muted_until: row.get("muted_until"),
        joined_at: row.get("joined_at"),
    }
}

fn conversation_from_joined_row(
    row: &postgres::Row,
    peer_user_id: Option<String>,
) -> ConversationView {
    let conversation_type: String = row.get("conversation_type");
    let conversation_id: String = row.get("conversation_id");
    let read_seq: i64 = row.get("read_seq");
    let last_message_seq: i64 = row.get("last_message_seq");
    ConversationView {
        conversation_id,
        conversation_type,
        name: row.get("name"),
        avatar_url: row.get("avatar_url"),
        announcement: row.get("announcement"),
        owner_user_id: row.get("owner_user_id"),
        member_count: i64::from(row.get::<_, i32>("member_count")),
        max_members: i64::from(row.get::<_, i32>("max_members")),
        status: row.get("status"),
        peer_user_id,
        last_message_id: row.get("last_message_id"),
        last_message_seq: last_message_seq.to_string(),
        last_message_at: row.get("last_message_at"),
        last_message_summary: row.get("last_message_summary"),
        unread_count: (last_message_seq - read_seq).max(0).to_string(),
        pinned: row.get("pinned"),
        muted: row.get("muted"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }
}

fn load_conversation_view(
    client: &mut impl GenericClient,
    app: &AppScope,
    conversation_id: &str,
    viewer_user_id: Option<&str>,
) -> Result<Option<ConversationView>, CloudError> {
    let viewer = viewer_user_id.unwrap_or("");
    let row = client.query_opt(
        &format!(
            "SELECT {CONVERSATION_COLUMNS}, COALESCE(r.read_seq, 0) AS read_seq, \
                    COALESCE(p.pinned, FALSE) AS pinned, COALESCE(p.muted, FALSE) AS muted, \
                    CASE WHEN $5 <> '' AND c.conversation_type = 'direct' THEN ( \
                        SELECT peer.user_id FROM im_cloud_conversation_members AS peer \
                        WHERE peer.tenant_id = c.tenant_id \
                          AND peer.organization_id = c.organization_id \
                          AND peer.application_id = c.application_id \
                          AND peer.environment = c.environment \
                          AND peer.conversation_id = c.conversation_id \
                          AND peer.user_id <> $5 AND peer.state = 'joined' \
                        ORDER BY peer.user_id ASC LIMIT 1 \
                    ) ELSE NULL END AS peer_user_id \
             FROM im_cloud_conversations c \
             LEFT JOIN im_cloud_read_cursors r \
               ON r.tenant_id = c.tenant_id AND r.organization_id = c.organization_id \
              AND r.application_id = c.application_id AND r.environment = c.environment \
              AND r.conversation_id = c.conversation_id AND r.user_id = $5 \
             LEFT JOIN im_cloud_conversation_preferences p \
               ON p.tenant_id = c.tenant_id AND p.organization_id = c.organization_id \
              AND p.application_id = c.application_id AND p.environment = c.environment \
              AND p.conversation_id = c.conversation_id AND p.user_id = $5 \
             WHERE c.tenant_id = $1 AND c.organization_id = $2 AND c.application_id = $3 \
               AND c.environment = $4 AND c.conversation_id = $6 \
               AND ($5 = '' OR EXISTS ( \
                   SELECT 1 FROM im_cloud_conversation_members AS viewer_member \
                   WHERE viewer_member.tenant_id = c.tenant_id \
                     AND viewer_member.organization_id = c.organization_id \
                     AND viewer_member.application_id = c.application_id \
                     AND viewer_member.environment = c.environment \
                     AND viewer_member.conversation_id = c.conversation_id \
                     AND viewer_member.user_id = $5 AND viewer_member.state = 'joined' \
               ))"
        ),
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &viewer,
            &conversation_id,
        ],
    )?;
    let Some(row) = row else {
        return Ok(None);
    };
    let conversation_type: String = row.get("conversation_type");
    let peer_user_id: Option<String> = row.get("peer_user_id");
    let read_seq: i64 = row.get("read_seq");
    let last_message_seq: i64 = row.get("last_message_seq");
    Ok(Some(ConversationView {
        conversation_id: row.get("conversation_id"),
        conversation_type,
        name: row.get("name"),
        avatar_url: row.get("avatar_url"),
        announcement: row.get("announcement"),
        owner_user_id: row.get("owner_user_id"),
        member_count: i64::from(row.get::<_, i32>("member_count")),
        max_members: i64::from(row.get::<_, i32>("max_members")),
        status: row.get("status"),
        peer_user_id,
        last_message_id: row.get("last_message_id"),
        last_message_seq: last_message_seq.to_string(),
        last_message_at: row.get("last_message_at"),
        last_message_summary: row.get("last_message_summary"),
        unread_count: if viewer.is_empty() {
            "0".to_owned()
        } else {
            (last_message_seq - read_seq).max(0).to_string()
        },
        pinned: row.get("pinned"),
        muted: row.get("muted"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
    }))
}

fn lock_conversation(
    client: &mut impl GenericClient,
    app: &AppScope,
    conversation_id: &str,
) -> Result<(), CloudError> {
    client
        .query_opt(
            "SELECT 1 FROM im_cloud_conversations \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 \
             FOR UPDATE",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
            ],
        )?
        .map(|_| ())
        .ok_or_else(|| CloudError::not_found("conversation not found"))
}

fn joined_member(
    client: &mut impl GenericClient,
    app: &AppScope,
    conversation_id: &str,
    user_id: &str,
) -> Result<ConversationMemberView, CloudError> {
    let row = client
        .query_opt(
            &format!(
                "SELECT {MEMBER_COLUMNS} FROM im_cloud_conversation_members \
                 WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
                   AND environment = $4 AND conversation_id = $5 AND user_id = $6 \
                   AND state = 'joined'"
            ),
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &conversation_id,
                &user_id,
            ],
        )?
        .ok_or_else(|| CloudError::forbidden("the user is not a member of this conversation"))?;
    Ok(member_from_row(&row))
}

fn sync_member_count(
    client: &mut impl GenericClient,
    app: &AppScope,
    conversation_id: &str,
) -> Result<(), CloudError> {
    client.execute(
        "UPDATE im_cloud_conversations \
         SET member_count = (SELECT COUNT(*) FROM im_cloud_conversation_members \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 AND state = 'joined'), \
             updated_at = NOW() \
         WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
           AND environment = $4 AND conversation_id = $5",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &conversation_id,
        ],
    )?;
    Ok(())
}

pub(crate) fn append_user_event(
    client: &mut impl GenericClient,
    app: &AppScope,
    user_id: &str,
    event_type: &str,
    conversation_id: Option<&str>,
    message_id: Option<&str>,
    payload: &Value,
) -> Result<(), CloudError> {
    // One statement allocates the per-user sequence, inserts the event row and
    // dual-writes its payload detail row.
    client.execute(
        "WITH upserted AS ( \
         INSERT INTO im_cloud_user_event_counters \
         (tenant_id, organization_id, application_id, environment, user_id, last_seq) \
         VALUES ($1, $2, $3, $4, $5, 1) \
         ON CONFLICT (tenant_id, organization_id, application_id, environment, user_id) \
         DO UPDATE SET last_seq = im_cloud_user_event_counters.last_seq + 1, \
             updated_at = NOW() \
         RETURNING user_id, last_seq), \
         inserted AS ( \
         INSERT INTO im_cloud_user_events \
         (tenant_id, organization_id, application_id, environment, user_id, event_seq, \
          event_type, conversation_id, message_id, payload_json) \
         SELECT $1, $2, $3, $4, user_id, last_seq, $6::text, $7::text, $8::text, $9::jsonb \
         FROM upserted \
         RETURNING tenant_id, organization_id, application_id, environment, user_id, \
           event_seq, payload_json, created_at) \
         INSERT INTO im_cloud_user_events_detail \
         (tenant_id, organization_id, application_id, environment, user_id, event_seq, \
          payload_json, created_at) \
         SELECT tenant_id, organization_id, application_id, environment, user_id, \
           event_seq, payload_json, created_at FROM inserted \
         WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &user_id,
            &event_type,
            &conversation_id,
            &message_id,
            payload,
        ],
    )?;
    Ok(())
}

/// Appends the same sync event for a bounded set of target users in one
/// statement: a single counter upsert per user, one event insert and one
/// payload detail insert. Statements are constant regardless of user count.
fn append_user_events(
    client: &mut impl GenericClient,
    app: &AppScope,
    user_ids: &[String],
    event_type: &str,
    conversation_id: Option<&str>,
    message_id: Option<&str>,
    payload: &Value,
) -> Result<(), CloudError> {
    if user_ids.is_empty() {
        return Ok(());
    }
    let user_ids = user_ids.to_vec();
    client.execute(
        "WITH targets AS ( \
         SELECT DISTINCT user_id FROM unnest($5::text[]) AS target(user_id)), \
         upserted AS ( \
         INSERT INTO im_cloud_user_event_counters \
         (tenant_id, organization_id, application_id, environment, user_id, last_seq) \
         SELECT $1, $2, $3, $4, user_id, 1 FROM targets \
         ON CONFLICT (tenant_id, organization_id, application_id, environment, user_id) \
         DO UPDATE SET last_seq = im_cloud_user_event_counters.last_seq + 1, \
             updated_at = NOW() \
         RETURNING user_id, last_seq), \
         inserted AS ( \
         INSERT INTO im_cloud_user_events \
         (tenant_id, organization_id, application_id, environment, user_id, event_seq, \
          event_type, conversation_id, message_id, payload_json) \
         SELECT $1, $2, $3, $4, user_id, last_seq, $6::text, $7::text, $8::text, $9::jsonb \
         FROM upserted \
         RETURNING tenant_id, organization_id, application_id, environment, user_id, \
           event_seq, payload_json, created_at) \
         INSERT INTO im_cloud_user_events_detail \
         (tenant_id, organization_id, application_id, environment, user_id, event_seq, \
          payload_json, created_at) \
         SELECT tenant_id, organization_id, application_id, environment, user_id, \
           event_seq, payload_json, created_at FROM inserted \
         WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &user_ids,
            &event_type,
            &conversation_id,
            &message_id,
            payload,
        ],
    )?;
    Ok(())
}

/// Appends a conversation event to every joined member with one set-based
/// statement instead of two round trips per member (previously O(members)
/// statements per message, which dominated group-message latency).
fn game_room_from_row(row: &postgres::Row) -> GameRoomView {
    let settings: Value = row.get("settings_json");
    let room = settings.get(GAME_ROOM_SETTINGS_KEY).cloned().unwrap_or_else(|| json!({}));
    GameRoomView {
        room_id: row.get("conversation_id"),
        conversation_id: row.get("conversation_id"),
        game_id: room
            .get("gameId")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        name: row.get("name"),
        owner_user_id: row.get("owner_user_id"),
        status: row.get("status"),
        member_count: i64::from(row.get::<_, i32>("member_count")),
        max_members: i64::from(row.get::<_, i32>("max_members")),
        metadata: room.get("metadata").cloned().unwrap_or_else(|| json!({})),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        dissolved_at: row.get("dissolved_at"),
    }
}

fn load_game_room_view(
    client: &mut impl GenericClient,
    app: &AppScope,
    room_id: &str,
) -> Result<Option<GameRoomView>, CloudError> {
    let row = client.query_opt(
        &format!(
            "SELECT {GAME_ROOM_COLUMNS} FROM im_cloud_conversations \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND conversation_id = $5 \
               AND conversation_type = 'group' \
               AND settings_json ? '{GAME_ROOM_SETTINGS_KEY}'"
        ),
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &room_id,
        ],
    )?;
    Ok(row.as_ref().map(game_room_from_row))
}

fn sync_game_room_member_count(
    client: &mut impl GenericClient,
    app: &AppScope,
    room_id: &str,
) -> Result<(), CloudError> {
    client.execute(
        "UPDATE im_cloud_conversations AS room \
         SET member_count = ( \
             SELECT COUNT(*)::int FROM im_cloud_conversation_members AS member \
             WHERE member.tenant_id = room.tenant_id \
               AND member.organization_id = room.organization_id \
               AND member.application_id = room.application_id \
               AND member.environment = room.environment \
               AND member.conversation_id = room.conversation_id \
               AND member.state = 'joined' \
         ), updated_at = NOW() \
         WHERE room.tenant_id = $1 AND room.organization_id = $2 \
           AND room.application_id = $3 AND room.environment = $4 \
           AND room.conversation_id = $5",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &room_id,
        ],
    )?;
    Ok(())
}

fn append_conversation_event(
    client: &mut impl GenericClient,
    app: &AppScope,
    conversation_id: &str,
    event_type: &str,
    payload: &Value,
) -> Result<(), CloudError> {
    let message_id = payload.get("messageId").and_then(Value::as_str);
    client.execute(
        "WITH members AS ( \
         SELECT user_id FROM im_cloud_conversation_members \
         WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
           AND environment = $4 AND conversation_id = $5 AND state = 'joined'), \
         upserted AS ( \
         INSERT INTO im_cloud_user_event_counters \
         (tenant_id, organization_id, application_id, environment, user_id, last_seq) \
         SELECT $1, $2, $3, $4, user_id, 1 FROM members \
         ON CONFLICT (tenant_id, organization_id, application_id, environment, user_id) \
         DO UPDATE SET last_seq = im_cloud_user_event_counters.last_seq + 1, \
             updated_at = NOW() \
         RETURNING user_id, last_seq), \
         inserted AS ( \
         INSERT INTO im_cloud_user_events \
         (tenant_id, organization_id, application_id, environment, user_id, event_seq, \
          event_type, conversation_id, message_id, payload_json) \
         SELECT $1, $2, $3, $4, user_id, last_seq, $6::text, $5, $7::text, $8::jsonb \
         FROM upserted \
         RETURNING tenant_id, organization_id, application_id, environment, user_id, \
           event_seq, payload_json, created_at) \
         INSERT INTO im_cloud_user_events_detail \
         (tenant_id, organization_id, application_id, environment, user_id, event_seq, \
          payload_json, created_at) \
         SELECT tenant_id, organization_id, application_id, environment, user_id, \
           event_seq, payload_json, created_at FROM inserted \
         WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &conversation_id,
            &event_type,
            &message_id,
            payload,
        ],
    )?;
    Ok(())
}

/// Re-opens/creates the two membership rows and read cursors of a direct
/// conversation in two set-based statements instead of one pair per member.
fn upsert_direct_members(
    client: &mut impl GenericClient,
    app: &AppScope,
    conversation_id: &str,
    user_ids: &[String],
) -> Result<(), CloudError> {
    let user_ids = user_ids.to_vec();
    client.execute(
        "INSERT INTO im_cloud_conversation_members \
         (tenant_id, organization_id, application_id, environment, conversation_id, \
          user_id, role, state, joined_at) \
         SELECT $1, $2, $3, $4, $5, member.user_id, 'member', 'joined', NOW() \
         FROM unnest($6::text[]) AS member(user_id) \
         ON CONFLICT (tenant_id, organization_id, application_id, environment, \
                      conversation_id, user_id) \
         DO UPDATE SET state = 'joined', updated_at = NOW(), \
             joined_at = COALESCE(im_cloud_conversation_members.joined_at, NOW())",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &conversation_id,
            &user_ids,
        ],
    )?;
    client.execute(
        "INSERT INTO im_cloud_read_cursors \
         (tenant_id, organization_id, application_id, environment, conversation_id, user_id) \
         SELECT $1, $2, $3, $4, $5, member.user_id \
         FROM unnest($6::text[]) AS member(user_id) \
         ON CONFLICT DO NOTHING",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &conversation_id,
            &user_ids,
        ],
    )?;
    Ok(())
}

fn cloud_moderation_content(payload: &Value) -> String {
    payload
        .get("text")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| payload.to_string())
}

fn normalize_resource_id(value: &str, label: &str) -> Result<String, CloudError> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 128 {
        return Err(CloudError::bad_request(format!(
            "{label} id must be 1 to 128 characters"
        )));
    }
    if value.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(CloudError::bad_request(format!(
            "{label} id must not contain whitespace or control characters"
        )));
    }
    Ok(value.to_owned())
}

fn normalize_user_id(value: &str) -> Result<String, CloudError> {
    normalize_resource_id(value, "user")
}

fn parse_seq(value: &str, field: &str) -> Result<i64, CloudError> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(0);
    }
    let parsed = value
        .parse::<i64>()
        .map_err(|_| CloudError::bad_request(format!("{field} must be a decimal int64 string")))?;
    if parsed < 0 {
        return Err(CloudError::bad_request(format!(
            "{field} must not be negative"
        )));
    }
    Ok(parsed)
}
