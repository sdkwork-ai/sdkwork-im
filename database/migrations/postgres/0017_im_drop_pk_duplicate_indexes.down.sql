-- sdkwork:migration-down
-- id: 0017_im_drop_pk_duplicate_indexes
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Restore the redundant indexes dropped by 0017.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE INDEX IF NOT EXISTS idx_im_realtime_device_events_scope_seq
    ON im_realtime_device_events (tenant_id, organization_id, client_route_scope_key, realtime_seq);

CREATE INDEX IF NOT EXISTS idx_im_presence_states_principal
    ON im_presence_states (tenant_id, organization_id, principal_kind, principal_id, device_id);

CREATE INDEX IF NOT EXISTS idx_im_audit_records_tenant_seq
    ON im_audit_records (tenant_id, organization_id, audit_seq);

CREATE INDEX IF NOT EXISTS idx_im_client_sync_events_window
    ON im_client_sync_events (tenant_id, organization_id, principal_kind, principal_id, device_id, sync_seq);

COMMIT;
