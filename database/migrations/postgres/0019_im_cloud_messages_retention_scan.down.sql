-- sdkwork:migration-down
-- id: 0019_im_cloud_messages_retention_scan
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud message retention expiry scan index added by 0019.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP INDEX IF EXISTS idx_im_cloud_messages_retention_scan;

COMMIT;
