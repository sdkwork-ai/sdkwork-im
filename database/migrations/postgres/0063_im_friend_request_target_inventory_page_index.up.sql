-- sdkwork:migration
-- id: 0063_im_friend_request_target_inventory_page_index
-- engine: postgres
-- module: im
-- purpose: Add a status-agnostic target friend-request inventory page index
--   matching (updated_at DESC, created_at DESC, request_id ASC) keyset order
--   used when the caller does not constrain status.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_friend_requests_target_inventory_page
    ON im_friend_requests (
        tenant_id, organization_id, target_user_id,
        updated_at DESC, created_at DESC, request_id ASC
    );
