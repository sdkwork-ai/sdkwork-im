-- sdkwork:migration
-- id: 0016_im_high_volume_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- purpose: Declare and enforce hard UTF-8 byte budgets on the remaining
--   high-volume IM event, runtime, normalized-state, favorite, and IM Cloud
--   payload/metadata columns so oversized payloads fail closed before storage.
--   Constraints attach NOT VALID and then validate online.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: brief ACCESS EXCLUSIVE to attach constraints, SHARE UPDATE EXCLUSIVE to validate
-- lock_timeout: 5s
-- statement_timeout: 180s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '180s';

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN
        SELECT *
        FROM (VALUES
            ('im_outbox_events', 'chk_im_outbox_events_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_inbox_events', 'chk_im_inbox_events_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_commit_journal', 'chk_im_commit_journal_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_realtime_device_events', 'chk_im_realtime_device_events_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_realtime_subscriptions', 'chk_im_realtime_subscriptions_payload_size', 'octet_length(subscriptions_json::text) <= 65536'),
            ('im_presence_states', 'chk_im_presence_states_payload_size', 'octet_length(payload_json::text) <= 16384'),
            ('im_realtime_disconnect_fences', 'chk_im_realtime_disconnect_fences_payload_size', 'octet_length(payload_json::text) <= 16384'),
            ('im_rtc_sessions', 'chk_im_rtc_sessions_payload_size', 'octet_length(payload_json::text) <= 262144'),
            ('im_audit_records', 'chk_im_audit_records_payload_size', 'payload IS NULL OR octet_length(payload) <= 131072'),
            ('im_automation_executions', 'chk_im_automation_executions_input_payload_size', 'input_payload_json IS NULL OR octet_length(input_payload_json::text) <= 131072'),
            ('im_conversations', 'chk_im_conversations_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_conversation_members', 'chk_im_conversation_members_attributes_size', 'octet_length(attributes_json::text) <= 65536'),
            ('im_conversation_members', 'chk_im_conversation_members_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_conversation_read_cursors', 'chk_im_conversation_read_cursors_payload_size', 'octet_length(payload_json::text) <= 65536'),
            ('im_registered_client_routes', 'chk_im_registered_client_routes_payload_size', 'octet_length(payload_json::text) <= 65536'),
            ('im_client_sync_events', 'chk_im_client_sync_events_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_client_sync_cursors', 'chk_im_client_sync_cursors_payload_size', 'octet_length(payload_json::text) <= 65536'),
            ('im_message_media_refs', 'chk_im_message_media_refs_snapshot_size', 'octet_length(media_resource_snapshot::text) <= 65536'),
            ('im_message_favorites', 'chk_im_message_favorites_title_size', 'octet_length(title) <= 2048'),
            ('im_message_favorites', 'chk_im_message_favorites_preview_size', 'octet_length(content_preview) <= 65536'),
            ('im_message_favorites', 'chk_im_message_favorites_source_name_size', 'octet_length(source_display_name) <= 1024'),
            ('im_cloud_applications', 'chk_im_cloud_applications_settings_size', 'octet_length(settings_json::text) <= 65536'),
            ('im_cloud_application_environments', 'chk_im_cloud_application_environments_settings_size', 'octet_length(settings_json::text) <= 65536'),
            ('im_cloud_credentials', 'chk_im_cloud_credentials_scopes_size', 'octet_length(scopes_json::text) <= 16384'),
            ('im_cloud_users', 'chk_im_cloud_users_profile_size', 'octet_length(profile_json::text) <= 65536'),
            ('im_cloud_users', 'chk_im_cloud_users_custom_fields_size', 'octet_length(custom_fields_json::text) <= 65536'),
            ('im_cloud_users', 'chk_im_cloud_users_tags_size', 'octet_length(tags_json::text) <= 16384'),
            ('im_cloud_conversations', 'chk_im_cloud_conversations_settings_size', 'octet_length(settings_json::text) <= 65536'),
            ('im_cloud_user_events', 'chk_im_cloud_user_events_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_cloud_usage_records', 'chk_im_cloud_usage_records_metadata_size', 'octet_length(metadata_json::text) <= 65536'),
            ('im_cloud_audit_records', 'chk_im_cloud_audit_records_metadata_size', 'octet_length(metadata_json::text) <= 65536')
        ) AS constraints(tbl, cname, expr)
    LOOP
        IF NOT EXISTS (
            SELECT 1
            FROM pg_constraint
            WHERE conname = item.cname
              AND conrelid = to_regclass(format('%I', item.tbl))
        ) THEN
            EXECUTE format(
                'ALTER TABLE %I ADD CONSTRAINT %I CHECK (%s) NOT VALID',
                item.tbl,
                item.cname,
                item.expr
            );
        END IF;
    END LOOP;
END
$$;

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN
        SELECT *
        FROM (VALUES
            ('im_outbox_events', 'chk_im_outbox_events_payload_size'),
            ('im_inbox_events', 'chk_im_inbox_events_payload_size'),
            ('im_commit_journal', 'chk_im_commit_journal_payload_size'),
            ('im_realtime_device_events', 'chk_im_realtime_device_events_payload_size'),
            ('im_realtime_subscriptions', 'chk_im_realtime_subscriptions_payload_size'),
            ('im_presence_states', 'chk_im_presence_states_payload_size'),
            ('im_realtime_disconnect_fences', 'chk_im_realtime_disconnect_fences_payload_size'),
            ('im_rtc_sessions', 'chk_im_rtc_sessions_payload_size'),
            ('im_audit_records', 'chk_im_audit_records_payload_size'),
            ('im_automation_executions', 'chk_im_automation_executions_input_payload_size'),
            ('im_conversations', 'chk_im_conversations_payload_size'),
            ('im_conversation_members', 'chk_im_conversation_members_attributes_size'),
            ('im_conversation_members', 'chk_im_conversation_members_payload_size'),
            ('im_conversation_read_cursors', 'chk_im_conversation_read_cursors_payload_size'),
            ('im_registered_client_routes', 'chk_im_registered_client_routes_payload_size'),
            ('im_client_sync_events', 'chk_im_client_sync_events_payload_size'),
            ('im_client_sync_cursors', 'chk_im_client_sync_cursors_payload_size'),
            ('im_message_media_refs', 'chk_im_message_media_refs_snapshot_size'),
            ('im_message_favorites', 'chk_im_message_favorites_title_size'),
            ('im_message_favorites', 'chk_im_message_favorites_preview_size'),
            ('im_message_favorites', 'chk_im_message_favorites_source_name_size'),
            ('im_cloud_applications', 'chk_im_cloud_applications_settings_size'),
            ('im_cloud_application_environments', 'chk_im_cloud_application_environments_settings_size'),
            ('im_cloud_credentials', 'chk_im_cloud_credentials_scopes_size'),
            ('im_cloud_users', 'chk_im_cloud_users_profile_size'),
            ('im_cloud_users', 'chk_im_cloud_users_custom_fields_size'),
            ('im_cloud_users', 'chk_im_cloud_users_tags_size'),
            ('im_cloud_conversations', 'chk_im_cloud_conversations_settings_size'),
            ('im_cloud_user_events', 'chk_im_cloud_user_events_payload_size'),
            ('im_cloud_usage_records', 'chk_im_cloud_usage_records_metadata_size'),
            ('im_cloud_audit_records', 'chk_im_cloud_audit_records_metadata_size')
        ) AS constraints(tbl, cname)
    LOOP
        IF EXISTS (
            SELECT 1
            FROM pg_constraint
            WHERE conname = item.cname
              AND conrelid = to_regclass(format('%I', item.tbl))
              AND NOT convalidated
        ) THEN
            EXECUTE format(
                'ALTER TABLE %I VALIDATE CONSTRAINT %I',
                item.tbl,
                item.cname
            );
        END IF;
    END LOOP;
END
$$;

COMMIT;
