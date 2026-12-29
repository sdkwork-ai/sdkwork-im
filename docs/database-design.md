# SDKWork IM Database Inventory

Status: active
Owner: `im-platform`
Generated: yes
Generator: `docs/sites/scripts/generate-contract-inventories.mjs`
Source contract: `database/contract/table-registry.json`
Specs: `DATABASE_SPEC.md`, `DOCUMENTATION_SPEC.md`

This inventory contains only tables owned by SDKWork IM. IAM, Agents, Drive, Knowledgebase, RTC,
and other sibling databases are external dependencies and are intentionally excluded.

## Persistence Authority

- PostgreSQL is the durable IM authority for normalized Conversation, Message, Member, ReadCursor,
  social, realtime, signaling, and operational state.
- `im_commit_journal` is immutable audit/integration evidence, not a source for rebuilding current state.
- `im_outbox_events` and `im_inbox_events` provide transactional integration delivery.
- A business mutation, its journal evidence, and required outbox event commit in one transaction.
- Current state is read from typed normalized tables. No second Message timeline or persisted read-model
  authority is allowed.
- Cross-domain identifiers are opaque references without physical foreign keys to sibling databases.

## Registry Summary

- Schema version: `1`
- Module: `im`
- Contract version: `2.1.0`
- Lifecycle strategy: `baseline-plus-migrations`
- Registered IM tables: 104
- Runtime engines: `postgres`

## Table Inventory

### instant_messaging (81)

| Table | Profile | Write owner | Authority role | Migration / DDL source |
| --- | --- | --- | --- | --- |
| `im_agent_dispatch` | `operational_state` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_audit_records` | `audit_log` | `audit-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_audit_records_detail` | `audit_log` | `audit-service` | system of record | `database/migrations/postgres/0030_im_audit_record_detail.up.sql` |
| `im_automation_executions` | `automation_execution` | `automation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_automation_executions_detail` | `automation_execution` | `automation-service` | system of record | `database/migrations/postgres/0026_im_automation_execution_detail.up.sql` |
| `im_client_sync_cursors` | `client_sync_cursor_authority` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_client_sync_cursors_detail` | `client_sync_cursor_authority` | `session-gateway` | system of record | `database/migrations/postgres/0058_im_client_sync_cursor_detail.up.sql` |
| `im_client_sync_events` | `client_sync_event_log` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_client_sync_events_detail` | `client_sync_event_log` | `session-gateway` | system of record | `database/migrations/postgres/0055_im_client_sync_event_detail.up.sql` |
| `im_cloud_application_environments` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_application_environments_detail` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0050_im_cloud_application_environment_detail.up.sql` |
| `im_cloud_applications` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_applications_detail` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0034_im_cloud_application_detail.up.sql` |
| `im_cloud_audit_records` | `audit_log` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_audit_records_detail` | `audit_log` | `im-cloud-service` | system of record | `database/migrations/postgres/0046_im_cloud_audit_detail.up.sql` |
| `im_cloud_conversation_counters` | `sequence_allocator` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_conversation_members` | `relation_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_conversation_preferences` | `user_preference` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_conversations` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_conversations_detail` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0051_im_cloud_conversation_settings_detail.up.sql` |
| `im_cloud_credentials` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_credentials_detail` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0039_im_cloud_credential_detail.up.sql` |
| `im_cloud_devices` | `relation_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_messages` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_messages_detail` | `operational_state` | `im-cloud-service` | system of record | `database/migrations/postgres/0020_im_cloud_message_detail.up.sql` |
| `im_cloud_read_cursors` | `operational_state` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_usage_records` | `event_log` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_usage_records_detail` | `event_log` | `im-cloud-service` | system of record | `database/migrations/postgres/0045_im_cloud_usage_detail.up.sql` |
| `im_cloud_user_event_counters` | `sequence_allocator` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_user_events` | `client_sync_event_log` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_user_events_detail` | `client_sync_event_log` | `im-cloud-service` | system of record | `database/migrations/postgres/0023_im_cloud_user_event_detail.up.sql` |
| `im_cloud_user_sessions` | `operational_state` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_users` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0013_im_cloud_core.up.sql` |
| `im_cloud_users_detail` | `tenant_entity` | `im-cloud-service` | system of record | `database/migrations/postgres/0037_im_cloud_user_detail.up.sql` |
| `im_commit_journal` | `event_log` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_commit_journal_detail` | `event_log` | `comms-conversation-service` | system of record | `database/migrations/postgres/0028_im_commit_journal_detail.up.sql` |
| `im_conversation_agent_assignments` | `conversation_agent_assignment` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_agent_binding` | `relation_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_business_bindings` | `relation_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_handoffs` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_knowledge_space_link` | `relation_entity` | `comms-conversation-service` | owned relation / operational state | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_member_preferences` | `member_preference` | `comms-conversation-service` | system of record | `database/migrations/postgres/0006_im_conversation_member_preferences.up.sql` |
| `im_conversation_members` | `conversation_member_authority` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_members_detail` | `conversation_member_authority` | `comms-conversation-service` | system of record | `database/migrations/postgres/0033_im_conversation_member_detail.up.sql` |
| `im_conversation_messages` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_messages_detail` | `tenant_entity` | `comms-conversation-service` | system of record | `database/migrations/postgres/0021_im_conversation_message_detail.up.sql` |
| `im_conversation_policies` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_profiles` | `entity_extension` | `comms-conversation-service` | system of record | `database/migrations/postgres/0007_im_conversation_profiles.up.sql` |
| `im_conversation_read_cursors` | `read_cursor_authority` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversation_seq_counters` | `sequence_allocator` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_conversations` | `conversation_authority` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_group_knowledge_launch_tickets` | `operational_state` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_group_knowledge_launch_tickets_detail` | `operational_state` | `comms-conversation-service` | system of record | `database/migrations/postgres/0052_im_group_knowledge_launch_ticket_detail.up.sql` |
| `im_inbox_events` | `inbox_event` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_inbox_events_detail` | `inbox_event` | `session-gateway` | system of record | `database/migrations/postgres/0054_im_inbox_event_detail.up.sql` |
| `im_message_favorites` | `user_preference` | `comms-conversation-service` | system of record | `database/migrations/postgres/0008_im_message_favorites.up.sql` |
| `im_message_media_refs` | `relation_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_message_media_refs_detail` | `relation_entity` | `comms-conversation-service` | system of record | `database/migrations/postgres/0056_im_message_media_ref_detail.up.sql` |
| `im_notification_tasks` | `notification_task` | `notification-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_notification_tasks_detail` | `notification_task` | `notification-service` | system of record | `database/migrations/postgres/0027_im_notification_task_detail.up.sql` |
| `im_outbox_events` | `outbox_event` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_outbox_events_detail` | `outbox_event` | `comms-conversation-service` | system of record | `database/migrations/postgres/0024_im_outbox_event_detail.up.sql` |
| `im_presence_states` | `presence_state` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_presence_states_detail` | `presence_state` | `session-gateway` | system of record | `database/migrations/postgres/0036_im_presence_state_detail.up.sql` |
| `im_realtime_checkpoints` | `checkpoint` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_realtime_device_events` | `event_log` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_realtime_device_events_detail` | `event_log` | `session-gateway` | system of record | `database/migrations/postgres/0025_im_realtime_device_event_detail.up.sql` |
| `im_realtime_disconnect_fences` | `coordination_fence` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_realtime_disconnect_fences_detail` | `coordination_fence` | `session-gateway` | system of record | `database/migrations/postgres/0049_im_realtime_disconnect_fence_detail.up.sql` |
| `im_realtime_subscription_scopes` | `fanout_index` | `session-gateway` | owned relation / operational state | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_realtime_subscriptions` | `subscription` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_realtime_subscriptions_detail` | `subscription` | `session-gateway` | system of record | `database/migrations/postgres/0053_im_realtime_subscription_detail.up.sql` |
| `im_registered_client_routes` | `realtime_route_authority` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_registered_client_routes_detail` | `realtime_route_authority` | `session-gateway` | system of record | `database/migrations/postgres/0057_im_registered_client_route_detail.up.sql` |
| `im_route_bindings` | `route_state` | `session-gateway` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_rtc_sessions` | `rtc_session` | `im-call-runtime` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_rtc_sessions_detail` | `rtc_session` | `im-call-runtime` | system of record | `database/migrations/postgres/0029_im_rtc_session_detail.up.sql` |
| `im_stream_frames` | `stream_frame_log` | `streaming-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_stream_frames_detail` | `stream_frame_log` | `streaming-service` | system of record | `database/migrations/postgres/0022_im_stream_frame_detail.up.sql` |
| `im_stream_sessions` | `stream_session` | `streaming-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_stream_sessions_detail` | `stream_session` | `streaming-service` | system of record | `database/migrations/postgres/0032_im_stream_session_detail.up.sql` |

### messaging (2)

| Table | Profile | Write owner | Authority role | Migration / DDL source |
| --- | --- | --- | --- | --- |
| `im_message_pins` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_message_reactions` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |

### organization (8)

| Table | Profile | Write owner | Authority role | Migration / DDL source |
| --- | --- | --- | --- | --- |
| `im_ban_records` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_channel_access_rules` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_chat_channels` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_chat_groups` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_group_members` | `tenant_entity` | `comms-conversation-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_invitations` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_space_members` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_spaces` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |

### social (10)

| Table | Profile | Write owner | Authority role | Migration / DDL source |
| --- | --- | --- | --- | --- |
| `im_contact_preferences` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_contact_recommendations` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_contact_tags` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_direct_chats` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_external_connections` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_external_member_links` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_friend_requests` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_friendships` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_shared_channel_policies` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_user_blocks` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |

### user (3)

| Table | Profile | Write owner | Authority role | Migration / DDL source |
| --- | --- | --- | --- | --- |
| `im_user_profiles` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |
| `im_user_profiles_detail` | `tenant_entity` | `social-service` | system of record | `database/migrations/postgres/0048_im_user_profile_detail.up.sql` |
| `im_user_settings` | `tenant_entity` | `social-service` | system of record | `database/ddl/baseline/postgres/0001_im_baseline.sql` |

## Contract Boundaries

Field definitions, indexes, constraints, retention, and migration ordering remain authoritative in
the registry-linked DDL and migration sources. The domain invariants are narrowed by
`specs/IM_DOMAIN_AND_PERSISTENCE_SPEC.md`; this generated file is a complete discovery inventory,
not a second schema definition.

## Regeneration And Verification

```bash
node docs/sites/scripts/generate-contract-inventories.mjs --write
node docs/sites/scripts/generate-contract-inventories.mjs --check
pnpm test:database-naming-standard
pnpm test:database-framework-standard
```
