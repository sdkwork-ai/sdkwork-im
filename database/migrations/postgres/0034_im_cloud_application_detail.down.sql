-- sdkwork:migration-down
-- id: 0034_im_cloud_application_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud application settings payload detail side table.
--   The legacy hot-row column remains dual-written, so rollback loses no
--   application settings data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_applications_detail;

COMMIT;
