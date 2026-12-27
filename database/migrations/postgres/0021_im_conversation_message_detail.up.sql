-- sdkwork:migration
-- id: 0021_im_conversation_message_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_conversation_messages with the scoped 1:1 payload
--   detail row and backfill existing message payloads while keeping the legacy
--   hot-row payload column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_conversation_messages_detail (
    tenant_id           TEXT NOT NULL,
    organization_id     TEXT NOT NULL DEFAULT '0',
    conversation_id     TEXT NOT NULL,
    message_seq         BIGINT NOT NULL,
    payload_json        JSONB NOT NULL,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_conversation_messages_detail
        PRIMARY KEY (tenant_id, organization_id, conversation_id, message_seq),
    CONSTRAINT fk_im_conversation_messages_detail_message
        FOREIGN KEY (tenant_id, organization_id, conversation_id, message_seq)
        REFERENCES im_conversation_messages (
            tenant_id, organization_id, conversation_id, message_seq
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_conversation_messages_detail_seq CHECK (message_seq > 0),
    CONSTRAINT chk_im_conversation_messages_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 524288
    )
);

INSERT INTO im_conversation_messages_detail (
    tenant_id,
    organization_id,
    conversation_id,
    message_seq,
    payload_json,
    created_at,
    updated_at
)
SELECT
    msg.tenant_id,
    msg.organization_id,
    msg.conversation_id,
    msg.message_seq,
    msg.payload_json,
    msg.created_at,
    msg.updated_at
FROM im_conversation_messages AS msg
WHERE NOT EXISTS (
    SELECT 1
    FROM im_conversation_messages_detail AS detail
    WHERE detail.tenant_id = msg.tenant_id
      AND detail.organization_id = msg.organization_id
      AND detail.conversation_id = msg.conversation_id
      AND detail.message_seq = msg.message_seq
)
ON CONFLICT (tenant_id, organization_id, conversation_id, message_seq) DO NOTHING;

COMMIT;
