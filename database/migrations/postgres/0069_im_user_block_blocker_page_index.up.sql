-- sdkwork:migration
-- id: 0069_im_user_block_blocker_page_index
-- engine: postgres
-- module: im
-- purpose: Add a blocker-scoped user block page index matching
--   (created_at DESC, block_id DESC) keyset order without a scope prefix.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_user_blocks_blocker_page
    ON im_user_blocks (
        tenant_id, organization_id, blocker_user_id,
        created_at DESC, block_id DESC
    );
