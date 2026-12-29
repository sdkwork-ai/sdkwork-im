-- sdkwork:migration
-- id: 0068_im_direct_chat_right_actor_page_index
-- engine: postgres
-- module: im
-- purpose: Add a right-actor direct-chat page index keyed by actor id and
--   status with (updated_at DESC, direct_chat_id DESC) keyset order.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_direct_chats_right_actor_page
    ON im_direct_chats (
        tenant_id, organization_id, right_actor_id, status,
        updated_at DESC, direct_chat_id DESC
    );
