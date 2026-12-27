-- sdkwork:migration-down
-- id: 0028_im_commit_journal_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM commit journal payload detail side table. The legacy
--   hot-row payload column remains dual-written, so rollback loses no
--   journal payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_commit_journal_detail;

COMMIT;
