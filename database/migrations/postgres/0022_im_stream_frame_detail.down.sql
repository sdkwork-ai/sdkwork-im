-- sdkwork:migration-down
-- id: 0022_im_stream_frame_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM stream frame payload detail side table. The legacy
--   hot-row payload column remains dual-written, so rollback loses no frame
--   payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_stream_frames_detail;

COMMIT;
