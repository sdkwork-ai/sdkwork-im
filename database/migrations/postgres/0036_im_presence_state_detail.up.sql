-- sdkwork:migration
-- id: 0036_im_presence_state_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_presence_states with the scoped 1:1 payload detail row
--   and backfill existing presence payloads while keeping the legacy hot-row
--   column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_presence_states_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    principal_kind TEXT NOT NULL,
    principal_id TEXT NOT NULL,
    device_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_presence_states_detail
        PRIMARY KEY (tenant_id, organization_id, principal_kind, principal_id, device_id),
    CONSTRAINT fk_im_presence_states_detail_state
        FOREIGN KEY (tenant_id, organization_id, principal_kind, principal_id, device_id)
        REFERENCES im_presence_states (
            tenant_id, organization_id, principal_kind, principal_id, device_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_presence_states_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 16384
    )
);

INSERT INTO im_presence_states_detail (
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
    state.tenant_id,
    state.organization_id,
    state.principal_kind,
    state.principal_id,
    state.device_id,
    state.payload_json,
    state.created_at,
    state.updated_at
FROM im_presence_states AS state
WHERE NOT EXISTS (
    SELECT 1
    FROM im_presence_states_detail AS detail
    WHERE detail.tenant_id = state.tenant_id
      AND detail.organization_id = state.organization_id
      AND detail.principal_kind = state.principal_kind
      AND detail.principal_id = state.principal_id
      AND detail.device_id = state.device_id
)
ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, device_id) DO NOTHING;

COMMIT;
