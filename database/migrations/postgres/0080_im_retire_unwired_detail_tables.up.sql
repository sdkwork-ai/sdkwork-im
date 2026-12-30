-- sdkwork:migration
-- id: 0080_im_retire_unwired_detail_tables
-- engine: postgres
-- module: im
-- purpose: Retire five compatibility payload detail tables that were never
--   wired into the runtime writers or readers: im_inbox_events_detail,
--   im_client_sync_events_detail, im_message_media_refs_detail,
--   im_registered_client_routes_detail, and im_client_sync_cursors_detail.
--   The parent tables remain authoritative and still carry the payload columns.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: exclusive
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS im_message_media_refs_detail;
DROP TABLE IF EXISTS im_inbox_events_detail;
DROP TABLE IF EXISTS im_registered_client_routes_detail;
DROP TABLE IF EXISTS im_client_sync_events_detail;
DROP TABLE IF EXISTS im_client_sync_cursors_detail;

COMMIT;
