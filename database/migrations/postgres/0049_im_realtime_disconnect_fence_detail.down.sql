-- sdkwork:migration-down
-- id: 0049_im_realtime_disconnect_fence_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the realtime disconnect fence payload detail side table. The
--   legacy hot-row column remains dual-written, so rollback loses no payload.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_realtime_disconnect_fences_detail;

COMMIT;
