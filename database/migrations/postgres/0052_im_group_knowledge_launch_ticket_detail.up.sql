-- sdkwork:migration
-- id: 0052_im_group_knowledge_launch_ticket_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_group_knowledge_launch_tickets with the scoped 1:1
--   replay-ciphertext detail row and backfill existing ticket ciphertext while
--   keeping the legacy hot-row column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_group_knowledge_launch_tickets_detail (
    id BIGINT NOT NULL,
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    ticket_ciphertext TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_group_knowledge_launch_tickets_detail PRIMARY KEY (id),
    CONSTRAINT fk_im_group_knowledge_launch_tickets_detail_ticket
        FOREIGN KEY (id)
        REFERENCES im_group_knowledge_launch_tickets (id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_group_knowledge_launch_tickets_detail_ciphertext_size CHECK (
        octet_length(ticket_ciphertext) <= 65536
    )
);

INSERT INTO im_group_knowledge_launch_tickets_detail (
    id,
    tenant_id,
    organization_id,
    ticket_ciphertext,
    created_at
)
SELECT
    ticket.id,
    ticket.tenant_id,
    ticket.organization_id,
    ticket.ticket_ciphertext,
    ticket.created_at
FROM im_group_knowledge_launch_tickets AS ticket
WHERE NOT EXISTS (
    SELECT 1
    FROM im_group_knowledge_launch_tickets_detail AS detail
    WHERE detail.id = ticket.id
)
ON CONFLICT (id) DO NOTHING;

COMMIT;
