-- sdkwork:migration
-- id: 0044_im_drop_unused_realtime_subscription_gin_index
-- engine: postgres
-- module: im
-- purpose: Drop idx_im_realtime_subscriptions_items_gin, an unused blanket
--   GIN index over the subscriptions_json payload column. Realtime
--   subscription matching reads derived rows through
--   im_realtime_subscription_scopes; no query filters subscriptions_json, so
--   the GIN index only adds write and vacuum cost while violating the
--   large-payload index rule.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_realtime_subscriptions_items_gin;
