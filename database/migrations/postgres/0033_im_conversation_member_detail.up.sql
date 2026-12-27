-- sdkwork:migration
-- id: 0033_im_conversation_member_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_conversation_members with the scoped 1:1 attributes
--   payload detail row and backfill existing member attributes while keeping
--   the legacy hot-row column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_conversation_members_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    conversation_id TEXT NOT NULL,
    principal_kind TEXT NOT NULL,
    principal_id TEXT NOT NULL,
    attributes_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_conversation_members_detail
        PRIMARY KEY (tenant_id, organization_id, conversation_id, principal_kind, principal_id),
    CONSTRAINT fk_im_conversation_members_detail_member
        FOREIGN KEY (tenant_id, organization_id, conversation_id, principal_kind, principal_id)
        REFERENCES im_conversation_members (
            tenant_id, organization_id, conversation_id, principal_kind, principal_id
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_conversation_members_detail_attributes_size CHECK (
        octet_length(attributes_json::text) <= 65536
    )
);

INSERT INTO im_conversation_members_detail (
    tenant_id,
    organization_id,
    conversation_id,
    principal_kind,
    principal_id,
    attributes_json,
    created_at,
    updated_at
)
SELECT
    member.tenant_id,
    member.organization_id,
    member.conversation_id,
    member.principal_kind,
    member.principal_id,
    member.attributes_json,
    member.created_at,
    member.updated_at
FROM im_conversation_members AS member
WHERE NOT EXISTS (
    SELECT 1
    FROM im_conversation_members_detail AS detail
    WHERE detail.tenant_id = member.tenant_id
      AND detail.organization_id = member.organization_id
      AND detail.conversation_id = member.conversation_id
      AND detail.principal_kind = member.principal_kind
      AND detail.principal_id = member.principal_id
)
ON CONFLICT (tenant_id, organization_id, conversation_id, principal_kind, principal_id) DO NOTHING;

COMMIT;
