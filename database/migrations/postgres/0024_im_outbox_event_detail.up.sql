-- sdkwork:migration
-- id: 0024_im_outbox_event_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_outbox_events with the scoped 1:1 payload detail row and
--   backfill existing outbox payloads while keeping the legacy hot-row payload
--   column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_outbox_events_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    outbox_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_outbox_events_detail
        PRIMARY KEY (tenant_id, organization_id, outbox_id),
    CONSTRAINT fk_im_outbox_events_detail_event
        FOREIGN KEY (tenant_id, organization_id, outbox_id)
        REFERENCES im_outbox_events (tenant_id, organization_id, outbox_id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_outbox_events_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 1048576
    )
);

INSERT INTO im_outbox_events_detail (
    tenant_id,
    organization_id,
    outbox_id,
    payload_json,
    created_at
)
SELECT
    event.tenant_id,
    event.organization_id,
    event.outbox_id,
    event.payload_json,
    event.created_at
FROM im_outbox_events AS event
WHERE NOT EXISTS (
    SELECT 1
    FROM im_outbox_events_detail AS detail
    WHERE detail.tenant_id = event.tenant_id
      AND detail.organization_id = event.organization_id
      AND detail.outbox_id = event.outbox_id
)
ON CONFLICT (tenant_id, organization_id, outbox_id) DO NOTHING;

COMMIT;
