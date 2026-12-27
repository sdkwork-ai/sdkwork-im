-- sdkwork:migration-down
-- id: 0032_im_stream_session_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM stream session payload detail side table. The legacy
--   hot-row payload column remains dual-written, so rollback loses no stream
--   session payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_stream_sessions_detail;

COMMIT;
