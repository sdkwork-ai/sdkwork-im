-- sdkwork:migration
-- id: 0071_im_external_member_link_connection_page_index
-- engine: postgres
-- module: im
-- purpose: Build the connection-scoped external member link page index with
--   exact (linked_at DESC, link_id DESC) order before the old connection
--   index is dropped in 0072.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_external_member_links_connection_page
    ON im_external_member_links (
        tenant_id, organization_id, connection_id, status,
        linked_at DESC, link_id DESC
    );
