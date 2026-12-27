-- sdkwork:migration
-- id: 0017_im_drop_pk_duplicate_indexes
-- engine: postgres
-- module: sdkwork-im
-- purpose: Drop four full indexes whose column order exactly duplicates the
--   table primary key. PostgreSQL already maintains the primary-key b-tree,
--   so the extra indexes only amplify insert/update WAL and heap maintenance
--   on realtime, presence, audit, and client-sync hot paths.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while each redundant index is dropped
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP INDEX IF EXISTS idx_im_realtime_device_events_scope_seq;
DROP INDEX IF EXISTS idx_im_presence_states_principal;
DROP INDEX IF EXISTS idx_im_audit_records_tenant_seq;
DROP INDEX IF EXISTS idx_im_client_sync_events_window;

COMMIT;
