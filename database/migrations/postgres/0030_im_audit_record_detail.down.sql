-- sdkwork:migration-down
-- id: 0030_im_audit_record_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM audit record payload detail side table. The legacy
--   hot-row payload column remains dual-written, so rollback loses no audit
--   payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_audit_records_detail;

COMMIT;
