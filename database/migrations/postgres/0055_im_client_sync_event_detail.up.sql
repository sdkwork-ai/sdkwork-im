-- sdkwork:migration
-- id: 0055_im_client_sync_event_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_client_sync_events with the scoped 1:1 payload detail
--   row and backfill existing client sync event payloads while keeping the
--   legacy hot-row column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_client_sync_events_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    principal_kind TEXT NOT NULL,
    principal_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    sync_seq BIGINT NOT NULL CHECK (sync_seq > 0),
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_client_sync_events_detail
        PRIMARY KEY (
            tenant_id, organization_id, principal_kind, principal_id, device_id, sync_seq
        ),
    CONSTRAINT fk_im_client_sync_events_detail_event
        FOREIGN KEY (
            tenant_id, organization_id, principal_kind, principal_id, device_id, sync_seq
        ) REFERENCES im_client_sync_events (
            tenant_id, organization_id, principal_kind, principal_id, device_id, sync_seq
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_client_sync_events_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 1048576
    )
);

INSERT INTO im_client_sync_events_detail (
    tenant_id,
    organization_id,
    principal_kind,
    principal_id,
    device_id,
    sync_seq,
    payload_json,
    created_at
)
SELECT
    event.tenant_id,
    event.organization_id,
    event.principal_kind,
    event.principal_id,
    event.device_id,
    event.sync_seq,
    event.payload_json,
    event.created_at
FROM im_client_sync_events AS event
WHERE NOT EXISTS (
    SELECT 1
    FROM im_client_sync_events_detail AS detail
    WHERE detail.tenant_id = event.tenant_id
      AND detail.organization_id = event.organization_id
      AND detail.principal_kind = event.principal_kind
      AND detail.principal_id = event.principal_id
      AND detail.device_id = event.device_id
      AND detail.sync_seq = event.sync_seq
)
ON CONFLICT (
    tenant_id, organization_id, principal_kind, principal_id, device_id, sync_seq
) DO NOTHING;

COMMIT;
