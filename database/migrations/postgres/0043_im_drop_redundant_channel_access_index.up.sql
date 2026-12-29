-- sdkwork:migration
-- id: 0043_im_drop_redundant_channel_access_index
-- engine: postgres
-- module: im
-- purpose: Drop idx_im_channel_access_rules_channel, whose columns are a
--   prefix of uk_im_channel_access_rules_target. The unique index already
--   serves every channel-scoped access-rule lookup and evaluation path, so
--   the second index only adds write amplification to rule inserts/deletes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_channel_access_rules_channel;
