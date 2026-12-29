-- sdkwork:migration
-- id: 0060_im_drop_old_notification_recipient_index
-- engine: postgres
-- module: im
-- purpose: Drop the superseded recipient notification index whose trailing
--   notification_id was ascending and therefore did not match the descending
--   keyset list order served by idx_im_notification_tasks_recipient_page.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_notification_tasks_recipient_updated;
