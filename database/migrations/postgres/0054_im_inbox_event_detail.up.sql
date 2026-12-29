-- sdkwork:migration
-- id: 0054_im_inbox_event_detail
-- engine: postgres
-- module: im
-- purpose: Expand im_inbox_events with the scoped 1:1 payload detail row and
--   backfill existing inbox event payloads while keeping the legacy hot-row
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

CREATE TABLE IF NOT EXISTS im_inbox_events_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    inbox_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_inbox_events_detail
        PRIMARY KEY (tenant_id, organization_id, inbox_id),
    CONSTRAINT fk_im_inbox_events_detail_event
        FOREIGN KEY (tenant_id, organization_id, inbox_id)
        REFERENCES im_inbox_events (tenant_id, organization_id, inbox_id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_inbox_events_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 1048576
    )
);

INSERT INTO im_inbox_events_detail (
    tenant_id,
    organization_id,
    inbox_id,
    payload_json,
    created_at,
    updated_at
)
SELECT
    event.tenant_id,
    event.organization_id,
    event.inbox_id,
    event.payload_json,
    event.created_at,
    event.updated_at
FROM im_inbox_events AS event
WHERE NOT EXISTS (
    SELECT 1
    FROM im_inbox_events_detail AS detail
    WHERE detail.tenant_id = event.tenant_id
      AND detail.organization_id = event.organization_id
      AND detail.inbox_id = event.inbox_id
)
ON CONFLICT (tenant_id, organization_id, inbox_id) DO NOTHING;

COMMIT;
