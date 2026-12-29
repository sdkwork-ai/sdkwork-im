-- sdkwork:migration
-- id: 0050_im_cloud_application_environment_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_cloud_application_environments with the scoped 1:1
--   settings payload detail row and backfill existing environment settings
--   while keeping the legacy hot-row column readable during the compatibility
--   window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_cloud_application_environments_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    settings_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_application_environments_detail
        PRIMARY KEY (tenant_id, organization_id, application_id, environment),
    CONSTRAINT fk_im_cloud_application_environments_detail_environment
        FOREIGN KEY (tenant_id, organization_id, application_id, environment)
        REFERENCES im_cloud_application_environments (
            tenant_id, organization_id, application_id, environment
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_application_environments_detail_settings_size
        CHECK (octet_length(settings_json::text) <= 65536)
);

INSERT INTO im_cloud_application_environments_detail (
    tenant_id,
    organization_id,
    application_id,
    environment,
    settings_json,
    created_at,
    updated_at
)
SELECT
    environment_row.tenant_id,
    environment_row.organization_id,
    environment_row.application_id,
    environment_row.environment,
    environment_row.settings_json,
    environment_row.created_at,
    environment_row.updated_at
FROM im_cloud_application_environments AS environment_row
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_application_environments_detail AS detail
    WHERE detail.tenant_id = environment_row.tenant_id
      AND detail.organization_id = environment_row.organization_id
      AND detail.application_id = environment_row.application_id
      AND detail.environment = environment_row.environment
)
ON CONFLICT (tenant_id, organization_id, application_id, environment) DO NOTHING;

COMMIT;
