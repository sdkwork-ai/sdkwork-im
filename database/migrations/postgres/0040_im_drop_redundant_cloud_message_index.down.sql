-- sdkwork:migration-down
-- id: 0040_im_drop_redundant_cloud_message_index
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

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_cloud_messages_conversation
    ON im_cloud_messages
        (tenant_id, organization_id, application_id, environment, conversation_id,
         message_seq DESC);
