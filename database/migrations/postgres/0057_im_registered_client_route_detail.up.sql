-- sdkwork:migration
-- id: 0057_im_registered_client_route_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_registered_client_routes with the scoped 1:1 route
--   payload detail row and backfill existing route payloads while keeping the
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

CREATE TABLE IF NOT EXISTS im_registered_client_routes_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    principal_kind TEXT NOT NULL,
    principal_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_registered_client_routes_detail
        PRIMARY KEY (tenant_id, organization_id, principal_kind, principal_id, device_id),
    CONSTRAINT fk_im_registered_client_routes_detail_route
        FOREIGN KEY (tenant_id, organization_id, principal_kind, principal_id, device_id)
        REFERENCES im_registered_client_routes (
            tenant_id, organization_id, principal_kind, principal_id, device_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_registered_client_routes_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 65536
    )
);

INSERT INTO im_registered_client_routes_detail (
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
    route.tenant_id,
    route.organization_id,
    route.principal_kind,
    route.principal_id,
    route.device_id,
    route.payload_json,
    route.created_at,
    route.updated_at
FROM im_registered_client_routes AS route
WHERE NOT EXISTS (
    SELECT 1
    FROM im_registered_client_routes_detail AS detail
    WHERE detail.tenant_id = route.tenant_id
      AND detail.organization_id = route.organization_id
      AND detail.principal_kind = route.principal_kind
      AND detail.principal_id = route.principal_id
      AND detail.device_id = route.device_id
)
ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, device_id) DO NOTHING;

COMMIT;
