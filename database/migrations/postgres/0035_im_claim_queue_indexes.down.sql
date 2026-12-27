-- sdkwork:migration-down
-- id: 0035_im_claim_queue_indexes
-- engine: postgres
-- module: im
-- purpose: Restore the prior notification claim index shape and drop the
--   domain-scoped outbox claim index.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_outbox_events_claim_domain;

DROP INDEX CONCURRENTLY IF EXISTS idx_im_notification_tasks_claim;
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_notification_tasks_claim
    ON im_notification_tasks (notification_status, available_at)
    WHERE notification_status = 'requested';
