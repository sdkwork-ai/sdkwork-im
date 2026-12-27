-- sdkwork:migration-down
-- id: 0023_im_cloud_user_event_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud per-user sync event payload detail side table.
--   The legacy hot-row payload column remains dual-written, so rollback loses
--   no event payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_user_events_detail;

COMMIT;
