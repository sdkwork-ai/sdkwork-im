-- sdkwork:migration
-- id: 0026_im_automation_execution_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_automation_executions with the scoped 1:1 payload detail
--   row and backfill existing input/output/execution payloads while keeping the
--   legacy hot-row columns readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_automation_executions_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    principal_kind TEXT NOT NULL,
    principal_id TEXT NOT NULL,
    execution_id TEXT NOT NULL,
    input_payload_json JSONB,
    output_payload_json JSONB,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_automation_executions_detail
        PRIMARY KEY (tenant_id, organization_id, principal_kind, principal_id, execution_id),
    CONSTRAINT fk_im_automation_executions_detail_execution
        FOREIGN KEY (tenant_id, organization_id, principal_kind, principal_id, execution_id)
        REFERENCES im_automation_executions (
            tenant_id, organization_id, principal_kind, principal_id, execution_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_automation_executions_detail_input_size CHECK (
        input_payload_json IS NULL OR octet_length(input_payload_json::text) <= 131072
    ),
    CONSTRAINT chk_im_automation_executions_detail_output_size CHECK (
        output_payload_json IS NULL OR octet_length(output_payload_json::text) <= 1048576
    ),
    CONSTRAINT chk_im_automation_executions_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 1048576
    )
);

INSERT INTO im_automation_executions_detail (
    tenant_id,
    organization_id,
    principal_kind,
    principal_id,
    execution_id,
    input_payload_json,
    output_payload_json,
    payload_json,
    created_at,
    updated_at
)
SELECT
    execution.tenant_id,
    execution.organization_id,
    execution.principal_kind,
    execution.principal_id,
    execution.execution_id,
    execution.input_payload_json,
    execution.output_payload_json,
    execution.payload_json,
    execution.created_at,
    execution.updated_at
FROM im_automation_executions AS execution
WHERE NOT EXISTS (
    SELECT 1
    FROM im_automation_executions_detail AS detail
    WHERE detail.tenant_id = execution.tenant_id
      AND detail.organization_id = execution.organization_id
      AND detail.principal_kind = execution.principal_kind
      AND detail.principal_id = execution.principal_id
      AND detail.execution_id = execution.execution_id
)
ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, execution_id) DO NOTHING;

COMMIT;
