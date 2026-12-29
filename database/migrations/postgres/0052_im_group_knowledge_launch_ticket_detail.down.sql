-- sdkwork:migration-down
-- id: 0052_im_group_knowledge_launch_ticket_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the group knowledgebase launch ticket ciphertext detail side
--   table. The legacy hot-row column remains dual-written, so rollback loses no
--   ticket ciphertext.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_group_knowledge_launch_tickets_detail;

COMMIT;
