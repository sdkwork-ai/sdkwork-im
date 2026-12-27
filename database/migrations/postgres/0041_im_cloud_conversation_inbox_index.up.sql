-- sdkwork:migration
-- id: 0041_im_cloud_conversation_inbox_index
-- engine: postgres
-- module: im
-- purpose: Add an active-only conversation inbox index whose columns exactly
--   match the per-user conversation list keyset order (last_message_at DESC
--   NULLS LAST, conversation_id DESC) under status = 'active'.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_cloud_conversations_active_inbox
    ON im_cloud_conversations
        (tenant_id, organization_id, application_id, environment,
         last_message_at DESC NULLS LAST, conversation_id DESC)
    WHERE status = 'active';
