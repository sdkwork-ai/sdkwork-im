-- sdkwork:migration
-- id: 0077_im_space_member_user_page_index
-- engine: postgres
-- module: im
-- purpose: Add a user-scoped space membership page index matching
--   (joined_at DESC) order and covering space_id for user-access lookups.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_space_members_user_page
    ON im_space_members (
        tenant_id, organization_id, user_id, joined_at DESC, space_id
    );
