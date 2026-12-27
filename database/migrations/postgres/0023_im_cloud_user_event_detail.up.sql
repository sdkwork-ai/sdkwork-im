-- sdkwork:migration
-- id: 0023_im_cloud_user_event_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_cloud_user_events with the scoped 1:1 payload detail row
--   and backfill existing per-user sync event payloads while keeping the
--   legacy hot-row payload column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS im_cloud_user_events_detail (
    tenant_id            TEXT NOT NULL,
    organization_id      TEXT NOT NULL DEFAULT '0',
    application_id       TEXT NOT NULL,
    environment          TEXT NOT NULL,
    user_id              TEXT NOT NULL,
    event_seq            BIGINT NOT NULL,
    payload_json         JSONB NOT NULL DEFAULT '{}'::JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_cloud_user_events_detail
        PRIMARY KEY (
            tenant_id, organization_id, application_id, environment, user_id, event_seq
        ),
    CONSTRAINT fk_im_cloud_user_events_detail_event
        FOREIGN KEY (
            tenant_id, organization_id, application_id, environment, user_id, event_seq
        ) REFERENCES im_cloud_user_events (
            tenant_id, organization_id, application_id, environment, user_id, event_seq
        ) ON DELETE CASCADE,
    CONSTRAINT chk_im_cloud_user_events_detail_payload_size
        CHECK (octet_length(payload_json::text) <= 1048576)
);

INSERT INTO im_cloud_user_events_detail (
    tenant_id,
    organization_id,
    application_id,
    environment,
    user_id,
    event_seq,
    payload_json,
    created_at
)
SELECT
    event.tenant_id,
    event.organization_id,
    event.application_id,
    event.environment,
    event.user_id,
    event.event_seq,
    event.payload_json,
    event.created_at
FROM im_cloud_user_events AS event
WHERE NOT EXISTS (
    SELECT 1
    FROM im_cloud_user_events_detail AS detail
    WHERE detail.tenant_id = event.tenant_id
      AND detail.organization_id = event.organization_id
      AND detail.application_id = event.application_id
      AND detail.environment = event.environment
      AND detail.user_id = event.user_id
      AND detail.event_seq = event.event_seq
)
ON CONFLICT (
    tenant_id, organization_id, application_id, environment, user_id, event_seq
) DO NOTHING;

COMMIT;
