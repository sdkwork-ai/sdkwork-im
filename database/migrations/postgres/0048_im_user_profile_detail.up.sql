-- sdkwork:migration
-- id: 0048_im_user_profile_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_user_profiles with the scoped 1:1 status/preferences
--   payload detail row and backfill existing profile payloads while keeping
--   the legacy hot-row columns readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_user_profiles_detail (
    tenant_id               TEXT NOT NULL,
    organization_id         TEXT NOT NULL DEFAULT '0',
    user_id                 TEXT NOT NULL,
    im_status_message       TEXT,
    im_notification_prefs   JSONB NOT NULL DEFAULT '{}'::JSONB,
    im_mute_settings        JSONB NOT NULL DEFAULT '{}'::JSONB,
    im_privacy_settings     JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_user_profiles_detail
        PRIMARY KEY (tenant_id, organization_id, user_id),
    CONSTRAINT fk_im_user_profiles_detail_profile
        FOREIGN KEY (tenant_id, organization_id, user_id)
        REFERENCES im_user_profiles (tenant_id, organization_id, user_id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_user_profiles_detail_status_message_size CHECK (
        im_status_message IS NULL OR octet_length(im_status_message) <= 65536
    ),
    CONSTRAINT chk_im_user_profiles_detail_notification_prefs_size CHECK (
        octet_length(im_notification_prefs::text) <= 65536
    ),
    CONSTRAINT chk_im_user_profiles_detail_mute_settings_size CHECK (
        octet_length(im_mute_settings::text) <= 65536
    ),
    CONSTRAINT chk_im_user_profiles_detail_privacy_settings_size CHECK (
        octet_length(im_privacy_settings::text) <= 65536
    )
);

INSERT INTO im_user_profiles_detail (
    tenant_id,
    organization_id,
    user_id,
    im_status_message,
    im_notification_prefs,
    im_mute_settings,
    im_privacy_settings,
    created_at,
    updated_at
)
SELECT
    profile.tenant_id,
    profile.organization_id,
    profile.user_id,
    profile.im_status_message,
    profile.im_notification_prefs,
    profile.im_mute_settings,
    profile.im_privacy_settings,
    profile.created_at,
    profile.updated_at
FROM im_user_profiles AS profile
WHERE NOT EXISTS (
    SELECT 1
    FROM im_user_profiles_detail AS detail
    WHERE detail.tenant_id = profile.tenant_id
      AND detail.organization_id = profile.organization_id
      AND detail.user_id = profile.user_id
)
ON CONFLICT (tenant_id, organization_id, user_id) DO NOTHING;

COMMIT;
