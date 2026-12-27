-- sdkwork:migration
-- id: 0040_im_drop_redundant_cloud_message_index
-- engine: postgres
-- module: im
-- purpose: Drop idx_im_cloud_messages_conversation, whose columns duplicate the
--   im_cloud_messages primary key (both timeline scan directions are served by
--   the primary-key b-tree). This removes write amplification from the
--   high-volume cloud message insert/update path.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_cloud_messages_conversation;
