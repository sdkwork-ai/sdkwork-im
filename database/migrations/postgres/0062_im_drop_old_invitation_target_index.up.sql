-- sdkwork:migration
-- id: 0062_im_drop_old_invitation_target_index
-- engine: postgres
-- module: im
-- purpose: Drop the superseded invitation target index now that the ordered
--   target page index exists.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_invitations_target;
