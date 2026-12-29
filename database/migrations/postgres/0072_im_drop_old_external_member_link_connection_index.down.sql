-- sdkwork:migration-down
-- id: 0072_im_drop_old_external_member_link_connection_index
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_external_member_links_connection
    ON im_external_member_links (tenant_id, organization_id, connection_id, status);
