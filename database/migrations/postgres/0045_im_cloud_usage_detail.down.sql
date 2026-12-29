-- sdkwork:migration-down
-- id: 0045_im_cloud_usage_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud usage metadata detail side table. The legacy
--   hot-row column remains dual-written, so rollback loses no usage metadata.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_usage_records_detail;

COMMIT;
