-- sdkwork:migration-down
-- id: 0033_im_conversation_member_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM conversation member attributes detail side table. The
--   legacy hot-row column remains dual-written, so rollback loses no member
--   attributes data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_conversation_members_detail;

COMMIT;
