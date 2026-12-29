-- sdkwork:migration
-- id: 0072_im_drop_old_external_member_link_connection_index
-- engine: postgres
-- module: im
-- purpose: Drop the superseded external member link connection index now that
--   the ordered connection page index contains its leading columns.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_external_member_links_connection;
