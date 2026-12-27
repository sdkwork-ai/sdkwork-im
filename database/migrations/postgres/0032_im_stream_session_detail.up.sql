-- sdkwork:migration
-- id: 0032_im_stream_session_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_stream_sessions with the scoped 1:1 payload detail row
--   and backfill existing stream session payloads while keeping the legacy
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

CREATE TABLE IF NOT EXISTS im_stream_sessions_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    stream_id TEXT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_stream_sessions_detail
        PRIMARY KEY (tenant_id, organization_id, stream_id),
    CONSTRAINT fk_im_stream_sessions_detail_session
        FOREIGN KEY (tenant_id, organization_id, stream_id)
        REFERENCES im_stream_sessions (tenant_id, organization_id, stream_id)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_stream_sessions_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 65536
    )
);

INSERT INTO im_stream_sessions_detail (
    tenant_id,
    organization_id,
    stream_id,
    payload_json,
    created_at,
    updated_at
)
SELECT
    session.tenant_id,
    session.organization_id,
    session.stream_id,
    session.payload_json,
    session.created_at,
    session.updated_at
FROM im_stream_sessions AS session
WHERE NOT EXISTS (
    SELECT 1
    FROM im_stream_sessions_detail AS detail
    WHERE detail.tenant_id = session.tenant_id
      AND detail.organization_id = session.organization_id
      AND detail.stream_id = session.stream_id
)
ON CONFLICT (tenant_id, organization_id, stream_id) DO NOTHING;

COMMIT;
