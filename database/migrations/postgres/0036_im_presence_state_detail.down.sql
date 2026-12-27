-- sdkwork:migration-down
-- id: 0036_im_presence_state_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM presence state payload detail side table. The legacy
--   hot-row column remains dual-written, so rollback loses no presence
--   payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_presence_states_detail;

COMMIT;
