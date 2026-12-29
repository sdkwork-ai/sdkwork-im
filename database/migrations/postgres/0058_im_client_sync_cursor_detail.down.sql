-- sdkwork:migration-down
-- id: 0058_im_client_sync_cursor_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the client sync cursor payload detail side table. The legacy
--   hot-row column remains readable, so rollback loses no payload.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_client_sync_cursors_detail;

COMMIT;
