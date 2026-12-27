-- sdkwork:migration
-- id: 0037_im_cloud_user_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_cloud_users with the scoped 1:1 profile/custom-fields/tags
--   payload detail row and backfill existing application user payloads while
--   keeping the legacy hot-row columns readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_cloud_users_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    profile_json         JSONB NOT NULL DEFAULT '{}'::JSONB,
    custom_fields_json   JSONB NOT NULL DEFAULT '{}'::JSONB,
    tags_json            JSONB NOT NULL DEFAULT '[]'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_users_detail
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, user_id),
    CONSTRAINT fk_im_cloud_users_detail_user
        FOREIGN KEY (tenant_id, organization_id, application_id, environment, user_id)
        REFERENCES im_cloud_users (tenant_id, organization_id, application_id, environment, user_id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_users_detail_profile_size
        CHECK (octet_length(profile_json::text) <= 65536),
    CONSTRAINT chk_im_cloud_users_detail_custom_fields_size
        CHECK (octet_length(custom_fields_json::text) <= 65536),
    CONSTRAINT chk_im_cloud_users_detail_tags_size
        CHECK (octet_length(tags_json::text) <= 16384)
);

INSERT INTO im_cloud_users_detail (
    tenant_id,
    organization_id,
    application_id,
    environment,
    user_id,
    profile_json,
    custom_fields_json,
    tags_json,
    created_at,
    updated_at
)
SELECT
    user_row.tenant_id,
    user_row.organization_id,
    user_row.application_id,
    user_row.environment,
    user_row.user_id,
    user_row.profile_json,
    user_row.custom_fields_json,
    user_row.tags_json,
    user_row.created_at,
    user_row.updated_at
FROM im_cloud_users AS user_row
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_users_detail AS detail
    WHERE detail.tenant_id = user_row.tenant_id
      AND detail.organization_id = user_row.organization_id
      AND detail.application_id = user_row.application_id
      AND detail.environment = user_row.environment
      AND detail.user_id = user_row.user_id
)
ON CONFLICT (tenant_id, organization_id, application_id, environment, user_id) DO NOTHING;

COMMIT;
