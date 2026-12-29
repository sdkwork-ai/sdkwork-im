-- sdkwork:migration-down
-- id: 0044_im_drop_unused_realtime_subscription_gin_index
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

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_realtime_subscriptions_items_gin
    ON im_realtime_subscriptions USING GIN (subscriptions_json);
