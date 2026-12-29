-- sdkwork:migration
-- id: 0058_im_client_sync_cursor_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_client_sync_cursors with the scoped 1:1 cursor payload
--   detail row and backfill existing cursor payloads while keeping the legacy
--   hot-row column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_client_sync_cursors_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    principal_kind TEXT NOT NULL,
    principal_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_client_sync_cursors_detail
        PRIMARY KEY (tenant_id, organization_id, principal_kind, principal_id, device_id),
    CONSTRAINT fk_im_client_sync_cursors_detail_cursor
        FOREIGN KEY (tenant_id, organization_id, principal_kind, principal_id, device_id)
        REFERENCES im_client_sync_cursors (
            tenant_id, organization_id, principal_kind, principal_id, device_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_client_sync_cursors_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 65536
    )
);

INSERT INTO im_client_sync_cursors_detail (
    tenant_id,
    organization_id,
    principal_kind,
    principal_id,
    device_id,
    payload_json,
    created_at,
    updated_at
)
SELECT
    cursor.tenant_id,
    cursor.organization_id,
    cursor.principal_kind,
    cursor.principal_id,
    cursor.device_id,
    cursor.payload_json,
    cursor.created_at,
    cursor.updated_at
FROM im_client_sync_cursors AS cursor
WHERE NOT EXISTS (
    SELECT 1
    FROM im_client_sync_cursors_detail AS detail
    WHERE detail.tenant_id = cursor.tenant_id
      AND detail.organization_id = cursor.organization_id
      AND detail.principal_kind = cursor.principal_kind
      AND detail.principal_id = cursor.principal_id
      AND detail.device_id = cursor.device_id
)
ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, device_id) DO NOTHING;

COMMIT;
