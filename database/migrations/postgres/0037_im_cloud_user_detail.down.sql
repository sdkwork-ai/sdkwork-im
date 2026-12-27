-- sdkwork:migration-down
-- id: 0037_im_cloud_user_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud application user payload detail side table. The
--   legacy hot-row columns remain dual-written, so rollback loses no user
--   profile/custom-fields/tags payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_users_detail;

COMMIT;
