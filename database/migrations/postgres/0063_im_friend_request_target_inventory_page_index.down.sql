-- sdkwork:migration-down
-- id: 0063_im_friend_request_target_inventory_page_index
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_friend_requests_target_inventory_page;
