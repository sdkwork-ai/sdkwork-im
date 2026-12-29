-- sdkwork:migration
-- id: 0076_im_group_member_page_index
-- engine: postgres
-- module: im
-- purpose: Add a group-member page index matching
--   (joined_at ASC, user_id ASC) keyset order without a role prefix.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_group_members_group_page
    ON im_group_members (
        tenant_id, organization_id, group_id, joined_at ASC, user_id ASC
    );
