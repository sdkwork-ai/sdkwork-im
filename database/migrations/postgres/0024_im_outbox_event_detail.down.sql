-- sdkwork:migration-down
-- id: 0024_im_outbox_event_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM outbox event payload detail side table. The legacy
--   hot-row payload column remains dual-written, so rollback loses no outbox
--   payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_outbox_events_detail;

COMMIT;
