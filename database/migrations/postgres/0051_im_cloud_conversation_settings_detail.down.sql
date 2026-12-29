-- sdkwork:migration-down
-- id: 0051_im_cloud_conversation_settings_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud conversation settings detail side table. The
--   legacy hot-row column remains dual-written, so rollback loses no settings.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_conversations_detail;

COMMIT;
