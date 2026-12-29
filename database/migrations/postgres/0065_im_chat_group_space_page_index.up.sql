-- sdkwork:migration
-- id: 0065_im_chat_group_space_page_index
-- engine: postgres
-- module: im
-- purpose: Add a space-scoped group page index matching
--   (created_at DESC, group_id DESC) keyset order.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_chat_groups_space_page
    ON im_chat_groups (
        tenant_id, organization_id, space_id, created_at DESC, group_id DESC
    )
    WHERE space_id IS NOT NULL;
