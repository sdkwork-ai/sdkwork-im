-- sdkwork:migration
-- id: 0039_im_cloud_credential_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_cloud_credentials with the scoped 1:1 scopes payload
--   detail row and backfill existing credential scopes while keeping the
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

CREATE TABLE IF NOT EXISTS im_cloud_credentials_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    credential_id        TEXT NOT NULL,
    scopes_json          JSONB NOT NULL DEFAULT '[]'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_credentials_detail
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, credential_id),
    CONSTRAINT fk_im_cloud_credentials_detail_credential
        FOREIGN KEY (tenant_id, organization_id, application_id, environment, credential_id)
        REFERENCES im_cloud_credentials (
            tenant_id, organization_id, application_id, environment, credential_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_credentials_detail_scopes_size
        CHECK (octet_length(scopes_json::text) <= 16384)
);

INSERT INTO im_cloud_credentials_detail (
    tenant_id,
    organization_id,
    application_id,
    environment,
    credential_id,
    scopes_json,
    created_at
)
SELECT
    credential.tenant_id,
    credential.organization_id,
    credential.application_id,
    credential.environment,
    credential.credential_id,
    credential.scopes_json,
    credential.created_at
FROM im_cloud_credentials AS credential
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_credentials_detail AS detail
    WHERE detail.tenant_id = credential.tenant_id
      AND detail.organization_id = credential.organization_id
      AND detail.application_id = credential.application_id
      AND detail.environment = credential.environment
      AND detail.credential_id = credential.credential_id
)
ON CONFLICT (tenant_id, organization_id, application_id, environment, credential_id) DO NOTHING;

COMMIT;
