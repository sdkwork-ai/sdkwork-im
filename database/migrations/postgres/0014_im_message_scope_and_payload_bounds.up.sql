-- sdkwork:migration
-- id: 0014_im_message_scope_and_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- purpose: Bind message identity constraints and message interaction foreign
--   keys to the full (tenant_id, organization_id) scope and enforce the
--   application payload byte bounds on the hot message tables. Message
--   uniqueness is organization-scoped so lookups and cascade actions can never
--   resolve a message across organization lanes; payload bounds fail closed
--   before oversized JSONB is stored.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: table for constraint replacement; concurrent reads stay possible
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE im_message_reactions
    DROP CONSTRAINT IF EXISTS fk_im_message_reactions_message;

ALTER TABLE im_message_pins
    DROP CONSTRAINT IF EXISTS fk_im_message_pins_message;

ALTER TABLE im_conversation_messages
    DROP CONSTRAINT IF EXISTS uk_im_conversation_messages_id;

ALTER TABLE im_conversation_messages
    ADD CONSTRAINT uk_im_conversation_messages_id
    UNIQUE (tenant_id, organization_id, message_id);

ALTER TABLE im_message_reactions
    ADD CONSTRAINT fk_im_message_reactions_message
    FOREIGN KEY (tenant_id, organization_id, message_id)
    REFERENCES im_conversation_messages (tenant_id, organization_id, message_id)
    ON DELETE CASCADE;

ALTER TABLE im_message_pins
    ADD CONSTRAINT fk_im_message_pins_message
    FOREIGN KEY (tenant_id, organization_id, message_id)
    REFERENCES im_conversation_messages (tenant_id, organization_id, message_id)
    ON DELETE CASCADE;

ALTER TABLE im_message_media_refs
    DROP CONSTRAINT IF EXISTS uk_im_message_media_refs_message_part;

ALTER TABLE im_message_media_refs
    ADD CONSTRAINT uk_im_message_media_refs_message_part
    UNIQUE (tenant_id, organization_id, message_id, part_index);

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'chk_im_conversation_messages_payload_size'
          AND conrelid = 'im_conversation_messages'::regclass
    ) THEN
        ALTER TABLE im_conversation_messages
            ADD CONSTRAINT chk_im_conversation_messages_payload_size
            CHECK (octet_length(payload_json::text) <= 524288);
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'chk_im_cloud_messages_payload_size'
          AND conrelid = 'im_cloud_messages'::regclass
    ) THEN
        ALTER TABLE im_cloud_messages
            ADD CONSTRAINT chk_im_cloud_messages_payload_size
            CHECK (octet_length(payload_json::text) <= 262144);
    END IF;
END
$$;

COMMIT;
