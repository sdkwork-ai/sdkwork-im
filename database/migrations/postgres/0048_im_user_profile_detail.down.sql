-- sdkwork:migration-down
-- id: 0048_im_user_profile_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM user profile payload detail side table. The legacy
--   hot-row columns remain dual-written, so rollback loses no profile payload.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_user_profiles_detail;

COMMIT;
