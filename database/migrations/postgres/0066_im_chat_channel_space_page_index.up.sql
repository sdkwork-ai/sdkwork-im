-- sdkwork:migration
-- id: 0066_im_chat_channel_space_page_index
-- engine: postgres
-- module: im
-- purpose: Add a space-scoped channel page index matching
--   (created_at DESC, channel_id DESC) keyset order.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_chat_channels_space_page
    ON im_chat_channels (
        tenant_id, organization_id, space_id, created_at DESC, channel_id DESC
    );
