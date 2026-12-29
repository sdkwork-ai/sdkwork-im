-- sdkwork:migration
-- id: 0045_im_cloud_usage_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_cloud_usage_records with the scoped 1:1 metadata payload
--   detail row and backfill existing usage metadata while keeping the legacy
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

CREATE TABLE IF NOT EXISTS im_cloud_usage_records_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    usage_id             TEXT NOT NULL,
    metadata_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    occurred_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_usage_records_detail
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, usage_id
        ),
    CONSTRAINT fk_im_cloud_usage_records_detail_record
        FOREIGN KEY (
            tenant_id, organization_id, application_id, environment, usage_id
        ) REFERENCES im_cloud_usage_records (
            tenant_id, organization_id, application_id, environment, usage_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_usage_records_detail_metadata_size
        CHECK (octet_length(metadata_json::text) <= 65536)
);

INSERT INTO im_cloud_usage_records_detail (
    tenant_id,
    organization_id,
    application_id,
    environment,
    usage_id,
    metadata_json,
    occurred_at
)
SELECT
    usage.tenant_id,
    usage.organization_id,
    usage.application_id,
    usage.environment,
    usage.usage_id,
    usage.metadata_json,
    usage.occurred_at
FROM im_cloud_usage_records AS usage
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_usage_records_detail AS detail
    WHERE detail.tenant_id = usage.tenant_id
      AND detail.organization_id = usage.organization_id
      AND detail.application_id = usage.application_id
      AND detail.environment = usage.environment
      AND detail.usage_id = usage.usage_id
)
ON CONFLICT (tenant_id, organization_id, application_id, environment, usage_id) DO NOTHING;

COMMIT;
