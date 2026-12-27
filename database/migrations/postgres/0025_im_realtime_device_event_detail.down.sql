-- sdkwork:migration-down
-- id: 0025_im_realtime_device_event_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM realtime device event payload detail side table. The
--   legacy hot-row payload column remains dual-written, so rollback loses no
--   realtime event payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_realtime_device_events_detail;

COMMIT;
