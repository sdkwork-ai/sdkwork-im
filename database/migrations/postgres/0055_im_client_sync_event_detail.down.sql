-- sdkwork:migration-down
-- id: 0055_im_client_sync_event_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the client sync event payload detail side table. The legacy
--   hot-row column remains readable, so rollback loses no event payload.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_client_sync_events_detail;

COMMIT;
