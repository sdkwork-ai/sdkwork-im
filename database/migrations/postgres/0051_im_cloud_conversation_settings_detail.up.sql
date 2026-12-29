-- sdkwork:migration
-- id: 0051_im_cloud_conversation_settings_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_cloud_conversations with the scoped 1:1 settings payload
--   detail row and backfill existing conversation settings while keeping the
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

CREATE TABLE IF NOT EXISTS im_cloud_conversations_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    conversation_id      TEXT NOT NULL,
    settings_json        JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_conversations_detail
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, conversation_id),
    CONSTRAINT fk_im_cloud_conversations_detail_conversation
        FOREIGN KEY (tenant_id, organization_id, application_id, environment, conversation_id)
        REFERENCES im_cloud_conversations (
            tenant_id, organization_id, application_id, environment, conversation_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_conversations_detail_settings_size
        CHECK (octet_length(settings_json::text) <= 65536)
);

INSERT INTO im_cloud_conversations_detail (
    tenant_id,
    organization_id,
    application_id,
    environment,
    conversation_id,
    settings_json,
    created_at,
    updated_at
)
SELECT
    conversation.tenant_id,
    conversation.organization_id,
    conversation.application_id,
    conversation.environment,
    conversation.conversation_id,
    conversation.settings_json,
    conversation.created_at,
    conversation.updated_at
FROM im_cloud_conversations AS conversation
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_conversations_detail AS detail
    WHERE detail.tenant_id = conversation.tenant_id
      AND detail.organization_id = conversation.organization_id
      AND detail.application_id = conversation.application_id
      AND detail.environment = conversation.environment
      AND detail.conversation_id = conversation.conversation_id
)
ON CONFLICT (tenant_id, organization_id, application_id, environment, conversation_id) DO NOTHING;

COMMIT;
