-- sdkwork:migration
-- id: 0034_im_cloud_application_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_cloud_applications with the scoped 1:1 settings payload
--   detail row and backfill existing application settings while keeping the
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

CREATE TABLE IF NOT EXISTS im_cloud_applications_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    settings_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_applications_detail
        PRIMARY KEY (tenant_id, organization_id, application_id),
    CONSTRAINT fk_im_cloud_applications_detail_application
        FOREIGN KEY (tenant_id, organization_id, application_id)
        REFERENCES im_cloud_applications (tenant_id, organization_id, application_id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_applications_detail_settings_size
        CHECK (octet_length(settings_json::text) <= 65536)
);

INSERT INTO im_cloud_applications_detail (
    tenant_id,
    organization_id,
    application_id,
    settings_json,
    created_at,
    updated_at
)
SELECT
    application.tenant_id,
    application.organization_id,
    application.application_id,
    application.settings_json,
    application.created_at,
    application.updated_at
FROM im_cloud_applications AS application
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_applications_detail AS detail
    WHERE detail.tenant_id = application.tenant_id
      AND detail.organization_id = application.organization_id
      AND detail.application_id = application.application_id
)
ON CONFLICT (tenant_id, organization_id, application_id) DO NOTHING;

COMMIT;
