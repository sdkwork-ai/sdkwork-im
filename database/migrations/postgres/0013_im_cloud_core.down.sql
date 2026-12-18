-- sdkwork:migration-down
-- id: 0013_im_cloud_core
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Roll back the IM Cloud core schema. This down migration exists for
--   schema rollback drills and removes only the additive im_cloud_* tables.

BEGIN;

DROP TABLE IF EXISTS im_cloud_audit_records;
DROP TABLE IF EXISTS im_cloud_usage_records;
DROP TABLE IF EXISTS im_cloud_user_events;
DROP TABLE IF EXISTS im_cloud_user_event_counters;
DROP TABLE IF EXISTS im_cloud_read_cursors;
DROP TABLE IF EXISTS im_cloud_messages;
DROP TABLE IF EXISTS im_cloud_conversation_counters;
DROP TABLE IF EXISTS im_cloud_conversation_preferences;
DROP TABLE IF EXISTS im_cloud_conversation_members;
DROP TABLE IF EXISTS im_cloud_conversations;
DROP TABLE IF EXISTS im_cloud_user_sessions;
DROP TABLE IF EXISTS im_cloud_devices;
DROP TABLE IF EXISTS im_cloud_users;
DROP TABLE IF EXISTS im_cloud_credentials;
DROP TABLE IF EXISTS im_cloud_application_environments;
DROP TABLE IF EXISTS im_cloud_applications;

COMMIT;
