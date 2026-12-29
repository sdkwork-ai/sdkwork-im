-- sdkwork:migration
-- id: 0074_im_drop_old_shared_channel_policy_connection_index
-- engine: postgres
-- module: im
-- purpose: Drop the superseded shared channel policy connection index now that
--   the ordered connection page index contains its leading columns.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_shared_channel_policies_connection;
