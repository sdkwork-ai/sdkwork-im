-- sdkwork:migration-down
-- id: 0038_im_jsonb_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the remaining normalized JSONB payload byte-budget
--   constraints added by 0038.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE im_automation_executions
    DROP CONSTRAINT IF EXISTS chk_im_automation_executions_output_payload_size;
ALTER TABLE im_automation_executions
    DROP CONSTRAINT IF EXISTS chk_im_automation_executions_payload_size;
ALTER TABLE im_spaces DROP CONSTRAINT IF EXISTS chk_im_spaces_settings_size;
ALTER TABLE im_chat_groups DROP CONSTRAINT IF EXISTS chk_im_chat_groups_settings_size;
ALTER TABLE im_chat_channels DROP CONSTRAINT IF EXISTS chk_im_chat_channels_settings_size;
ALTER TABLE im_user_profiles DROP CONSTRAINT IF EXISTS chk_im_user_profiles_notification_prefs_size;
ALTER TABLE im_user_profiles DROP CONSTRAINT IF EXISTS chk_im_user_profiles_mute_settings_size;
ALTER TABLE im_user_profiles DROP CONSTRAINT IF EXISTS chk_im_user_profiles_privacy_settings_size;
ALTER TABLE im_user_settings DROP CONSTRAINT IF EXISTS chk_im_user_settings_value_size;

COMMIT;
