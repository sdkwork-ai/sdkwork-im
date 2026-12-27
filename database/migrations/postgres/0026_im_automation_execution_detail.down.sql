-- sdkwork:migration-down
-- id: 0026_im_automation_execution_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM automation execution payload detail side table. The
--   legacy hot-row payload columns remain dual-written, so rollback loses no
--   automation execution payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_automation_executions_detail;

COMMIT;
