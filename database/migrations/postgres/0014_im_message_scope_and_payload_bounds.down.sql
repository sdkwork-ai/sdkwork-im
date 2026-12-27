-- sdkwork:migration-down
-- id: 0014_im_message_scope_and_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Roll back the organization-scoped message constraints and payload
--   byte bounds added by 0014 on pre-launch development schemas.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE im_conversation_messages
    DROP CONSTRAINT IF EXISTS chk_im_conversation_messages_payload_size;

ALTER TABLE im_cloud_messages
    DROP CONSTRAINT IF EXISTS chk_im_cloud_messages_payload_size;

ALTER TABLE im_message_reactions
    DROP CONSTRAINT IF EXISTS fk_im_message_reactions_message;

ALTER TABLE im_message_pins
    DROP CONSTRAINT IF EXISTS fk_im_message_pins_message;

ALTER TABLE im_conversation_messages
    DROP CONSTRAINT IF EXISTS uk_im_conversation_messages_id;

ALTER TABLE im_conversation_messages
    ADD CONSTRAINT uk_im_conversation_messages_id
    UNIQUE (tenant_id, message_id);

ALTER TABLE im_message_reactions
    ADD CONSTRAINT fk_im_message_reactions_message
    FOREIGN KEY (tenant_id, message_id)
    REFERENCES im_conversation_messages (tenant_id, message_id)
    ON DELETE CASCADE;

ALTER TABLE im_message_pins
    ADD CONSTRAINT fk_im_message_pins_message
    FOREIGN KEY (tenant_id, message_id)
    REFERENCES im_conversation_messages (tenant_id, message_id)
    ON DELETE CASCADE;

ALTER TABLE im_message_media_refs
    DROP CONSTRAINT IF EXISTS uk_im_message_media_refs_message_part;

ALTER TABLE im_message_media_refs
    ADD CONSTRAINT uk_im_message_media_refs_message_part
    UNIQUE (tenant_id, message_id, part_index);

COMMIT;
