-- sdkwork:migration
-- id: 0042_im_drop_redundant_message_timeline_index
-- engine: postgres
-- module: im
-- purpose: Drop idx_im_messages_tenant_conv_seq, whose columns duplicate the
--   im_conversation_messages primary key (tenant_id, organization_id,
--   conversation_id, message_seq). The primary-key b-tree serves both
--   timeline scan directions, so the duplicate index only adds write
--   amplification to the high-volume message insert/delete path.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_messages_tenant_conv_seq;
