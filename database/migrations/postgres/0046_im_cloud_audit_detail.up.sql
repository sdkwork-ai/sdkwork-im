-- sdkwork:migration
-- id: 0046_im_cloud_audit_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_cloud_audit_records with the scoped 1:1 metadata payload
--   detail row and backfill existing audit metadata while keeping the legacy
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

CREATE TABLE IF NOT EXISTS im_cloud_audit_records_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    audit_id             TEXT NOT NULL,
    metadata_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_audit_records_detail
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, audit_id
        ),
    CONSTRAINT fk_im_cloud_audit_records_detail_record
        FOREIGN KEY (
            tenant_id, organization_id, application_id, environment, audit_id
        ) REFERENCES im_cloud_audit_records (
            tenant_id, organization_id, application_id, environment, audit_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_audit_records_detail_metadata_size
        CHECK (octet_length(metadata_json::text) <= 65536)
);

INSERT INTO im_cloud_audit_records_detail (
    tenant_id,
    organization_id,
    application_id,
    environment,
    audit_id,
    metadata_json,
    created_at
)
SELECT
    audit.tenant_id,
    audit.organization_id,
    audit.application_id,
    audit.environment,
    audit.audit_id,
    audit.metadata_json,
    audit.created_at
FROM im_cloud_audit_records AS audit
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_audit_records_detail AS detail
    WHERE detail.tenant_id = audit.tenant_id
      AND detail.organization_id = audit.organization_id
      AND detail.application_id = audit.application_id
      AND detail.environment = audit.environment
      AND detail.audit_id = audit.audit_id
)
ON CONFLICT (tenant_id, organization_id, application_id, environment, audit_id) DO NOTHING;

COMMIT;
