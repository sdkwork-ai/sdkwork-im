-- sdkwork:migration-down
-- id: 0029_im_rtc_session_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM RTC session payload detail side table. The legacy
--   hot-row payload column remains dual-written, so rollback loses no RTC
--   session payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_rtc_sessions_detail;

COMMIT;
