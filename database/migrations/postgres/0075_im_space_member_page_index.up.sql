-- sdkwork:migration
-- id: 0075_im_space_member_page_index
-- engine: postgres
-- module: im
-- purpose: Add a space-member page index matching
--   (joined_at ASC, user_id ASC) keyset order without a role prefix.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_space_members_space_page
    ON im_space_members (
        tenant_id, organization_id, space_id, joined_at ASC, user_id ASC
    );
