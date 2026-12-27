-- sdkwork:migration-down
-- id: 0021_im_conversation_message_detail
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the IM core conversation message payload detail side table.
--   The legacy hot-row payload column remains dual-written, so rollback loses
--   no message payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_conversation_messages_detail;

COMMIT;
