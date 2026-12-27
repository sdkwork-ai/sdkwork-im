-- sdkwork:migration
-- id: 0035_im_claim_queue_indexes
-- engine: postgres
-- module: im
-- purpose: Optimize the high-concurrency outbox and notification claim queues:
--   add a domain-scoped partial outbox pending index matching the relay claim
--   predicate/order, and replace the notification claim index with the exact
--   (available_at, notification_id) partial order.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min
--
-- Run each statement outside a transaction (CREATE/DROP INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_outbox_events_claim_domain
    ON im_outbox_events (tenant_id, organization_id, aggregate_type, available_at, outbox_id)
    WHERE publish_status = 'pending';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_notification_tasks_claim;
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_notification_tasks_claim
    ON im_notification_tasks (available_at, notification_id)
    WHERE notification_status = 'requested';
