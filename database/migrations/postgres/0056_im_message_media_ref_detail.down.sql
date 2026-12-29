-- sdkwork:migration-down
-- id: 0056_im_message_media_ref_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the message media resource snapshot detail side table. The
--   legacy hot-row column remains readable, so rollback loses no snapshot.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_message_media_refs_detail;

COMMIT;
