-- sdkwork:migration-down
-- id: 0050_im_cloud_application_environment_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud application environment settings detail table.
--   The legacy hot-row column remains dual-written, so rollback loses no
--   environment settings.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_application_environments_detail;

COMMIT;
