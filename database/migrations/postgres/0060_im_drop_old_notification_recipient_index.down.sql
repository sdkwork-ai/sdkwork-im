-- sdkwork:migration-down
-- id: 0060_im_drop_old_notification_recipient_index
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

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_notification_tasks_recipient_updated
    ON im_notification_tasks (
        tenant_id, organization_id, recipient_kind, recipient_id,
        updated_at DESC, notification_id
    );
