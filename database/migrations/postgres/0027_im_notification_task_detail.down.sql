-- sdkwork:migration-down
-- id: 0027_im_notification_task_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM notification task payload detail side table. The legacy
--   hot-row payload column remains dual-written, so rollback loses no
--   notification payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_notification_tasks_detail;

COMMIT;
