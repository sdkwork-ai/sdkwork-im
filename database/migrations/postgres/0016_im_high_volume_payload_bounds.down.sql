-- sdkwork:migration-down
-- id: 0016_im_high_volume_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Remove the high-volume IM payload byte-bound constraints added by 0016.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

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
        EXECUTE format(
            'ALTER TABLE IF EXISTS %I DROP CONSTRAINT IF EXISTS %I',
            item.tbl,
            item.cname
        );
    END LOOP;
END
$$;

COMMIT;
