-- sdkwork:migration
-- id: 0073_im_shared_channel_policy_connection_page_index
-- engine: postgres
-- module: im
-- purpose: Build the connection-scoped shared channel policy page index with
--   exact (applied_at DESC, policy_id DESC) order before the old connection
--   index is dropped in 0074.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_shared_channel_policies_connection_page
    ON im_shared_channel_policies (
        tenant_id, organization_id, connection_id, status,
        applied_at DESC, policy_id DESC
    );
