-- sdkwork:migration
-- id: 0070_im_user_block_blocked_page_index
-- engine: postgres
-- module: im
-- purpose: Add a blocked-user user block page index matching
--   (created_at DESC, block_id DESC) order without a scope prefix.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_user_blocks_blocked_page
    ON im_user_blocks (
        tenant_id, organization_id, blocked_user_id,
        created_at DESC, block_id DESC
    );
