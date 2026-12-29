-- sdkwork:migration
-- id: 0056_im_message_media_ref_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_message_media_refs with the scoped 1:1 media resource
--   snapshot detail row and backfill existing snapshots while keeping the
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

CREATE TABLE IF NOT EXISTS im_message_media_refs_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    conversation_id TEXT NOT NULL,
    message_seq BIGINT NOT NULL,
    part_index INTEGER NOT NULL CHECK (part_index >= 0),
    media_resource_snapshot JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_message_media_refs_detail
        PRIMARY KEY (tenant_id, organization_id, conversation_id, message_seq, part_index),
    CONSTRAINT fk_im_message_media_refs_detail_media
        FOREIGN KEY (tenant_id, organization_id, conversation_id, message_seq, part_index)
        REFERENCES im_message_media_refs (
            tenant_id, organization_id, conversation_id, message_seq, part_index
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_message_media_refs_detail_snapshot_size CHECK (
        octet_length(media_resource_snapshot::text) <= 65536
    )
);

INSERT INTO im_message_media_refs_detail (
    tenant_id,
    organization_id,
    conversation_id,
    message_seq,
    part_index,
    media_resource_snapshot,
    created_at,
    updated_at
)
SELECT
    media.tenant_id,
    media.organization_id,
    media.conversation_id,
    media.message_seq,
    media.part_index,
    media.media_resource_snapshot,
    media.created_at,
    media.updated_at
FROM im_message_media_refs AS media
WHERE NOT EXISTS (
    SELECT 1
    FROM im_message_media_refs_detail AS detail
    WHERE detail.tenant_id = media.tenant_id
      AND detail.organization_id = media.organization_id
      AND detail.conversation_id = media.conversation_id
      AND detail.message_seq = media.message_seq
      AND detail.part_index = media.part_index
)
ON CONFLICT (tenant_id, organization_id, conversation_id, message_seq, part_index) DO NOTHING;

COMMIT;
