-- sdkwork:migration-down
-- id: 0039_im_cloud_credential_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud credential scopes payload detail side table. The
--   legacy hot-row column remains dual-written, so rollback loses no
--   credential scope data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_credentials_detail;

COMMIT;
