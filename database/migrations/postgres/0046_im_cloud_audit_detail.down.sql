-- sdkwork:migration-down
-- id: 0046_im_cloud_audit_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud audit metadata detail side table. The legacy
--   hot-row column remains dual-written, so rollback loses no audit metadata.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_audit_records_detail;

COMMIT;
