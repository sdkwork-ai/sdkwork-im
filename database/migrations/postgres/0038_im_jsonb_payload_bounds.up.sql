-- sdkwork:migration
-- id: 0038_im_jsonb_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- purpose: Declare and enforce UTF-8 byte budgets on the remaining unbounded
--   normalized JSONB payload columns (automation execution outputs, space/
--   group/channel settings, user profile settings, and user setting values).
--   Constraints attach NOT VALID and validate online.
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
            ('im_automation_executions', 'chk_im_automation_executions_output_payload_size', 'output_payload_json IS NULL OR octet_length(output_payload_json::text) <= 1048576'),
            ('im_automation_executions', 'chk_im_automation_executions_payload_size', 'octet_length(payload_json::text) <= 1048576'),
            ('im_spaces', 'chk_im_spaces_settings_size', 'octet_length(settings_json::text) <= 65536'),
            ('im_chat_groups', 'chk_im_chat_groups_settings_size', 'octet_length(settings_json::text) <= 65536'),
            ('im_chat_channels', 'chk_im_chat_channels_settings_size', 'octet_length(settings_json::text) <= 65536'),
            ('im_user_profiles', 'chk_im_user_profiles_notification_prefs_size', 'octet_length(im_notification_prefs::text) <= 65536'),
            ('im_user_profiles', 'chk_im_user_profiles_mute_settings_size', 'octet_length(im_mute_settings::text) <= 65536'),
            ('im_user_profiles', 'chk_im_user_profiles_privacy_settings_size', 'octet_length(im_privacy_settings::text) <= 65536'),
            ('im_user_settings', 'chk_im_user_settings_value_size', 'octet_length(setting_value::text) <= 65536')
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
            ('im_automation_executions', 'chk_im_automation_executions_output_payload_size'),
            ('im_automation_executions', 'chk_im_automation_executions_payload_size'),
            ('im_spaces', 'chk_im_spaces_settings_size'),
            ('im_chat_groups', 'chk_im_chat_groups_settings_size'),
            ('im_chat_channels', 'chk_im_chat_channels_settings_size'),
            ('im_user_profiles', 'chk_im_user_profiles_notification_prefs_size'),
            ('im_user_profiles', 'chk_im_user_profiles_mute_settings_size'),
            ('im_user_profiles', 'chk_im_user_profiles_privacy_settings_size'),
            ('im_user_settings', 'chk_im_user_settings_value_size')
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
