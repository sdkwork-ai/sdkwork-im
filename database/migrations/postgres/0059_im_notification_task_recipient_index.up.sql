-- sdkwork:migration
-- id: 0059_im_notification_task_recipient_index
-- engine: postgres
-- module: im
-- purpose: Build the recipient notification page index with exact
--   (updated_at DESC, notification_id DESC) keyset order. The previous
--   recipient index had notification_id ascending, so descending keyset
--   pages could not read the full order from the index. The new index is
--   built before the old one is dropped in 0060 to avoid an index gap.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_notification_tasks_recipient_page
    ON im_notification_tasks (
        tenant_id, organization_id, recipient_kind, recipient_id,
        updated_at DESC, notification_id DESC
    );
