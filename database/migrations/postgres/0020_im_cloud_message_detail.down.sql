-- sdkwork:migration-down
-- id: 0020_im_cloud_message_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM Cloud message payload detail side table added by 0020.
--   The legacy hot-row payload column remains intact, so rollback loses no
--   payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_cloud_messages_detail;

COMMIT;
