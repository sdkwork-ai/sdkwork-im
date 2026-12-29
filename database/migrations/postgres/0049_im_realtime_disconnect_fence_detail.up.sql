-- sdkwork:migration
-- id: 0049_im_realtime_disconnect_fence_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_realtime_disconnect_fences with the scoped 1:1 audit
--   payload detail row and backfill existing fence payloads while keeping the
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

CREATE TABLE IF NOT EXISTS im_realtime_disconnect_fences_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    principal_kind TEXT NOT NULL,
    principal_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_realtime_disconnect_fences_detail
        PRIMARY KEY (tenant_id, organization_id, principal_kind, principal_id, device_id),
    CONSTRAINT fk_im_realtime_disconnect_fences_detail_fence
        FOREIGN KEY (tenant_id, organization_id, principal_kind, principal_id, device_id)
        REFERENCES im_realtime_disconnect_fences (
            tenant_id, organization_id, principal_kind, principal_id, device_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_realtime_disconnect_fences_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 16384
    )
);

INSERT INTO im_realtime_disconnect_fences_detail (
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
    fence.tenant_id,
    fence.organization_id,
    fence.principal_kind,
    fence.principal_id,
    fence.device_id,
    fence.payload_json,
    fence.created_at,
    fence.updated_at
FROM im_realtime_disconnect_fences AS fence
WHERE NOT EXISTS (
    SELECT 1
    FROM im_realtime_disconnect_fences_detail AS detail
    WHERE detail.tenant_id = fence.tenant_id
      AND detail.organization_id = fence.organization_id
      AND detail.principal_kind = fence.principal_kind
      AND detail.principal_id = fence.principal_id
      AND detail.device_id = fence.device_id
)
ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, device_id) DO NOTHING;

COMMIT;
