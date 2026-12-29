-- sdkwork:migration-down
-- id: 0042_im_drop_redundant_message_timeline_index
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_messages_tenant_conv_seq
    ON im_conversation_messages (tenant_id, organization_id, conversation_id, message_seq DESC);
