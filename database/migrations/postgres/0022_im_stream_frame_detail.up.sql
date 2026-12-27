-- sdkwork:migration
-- id: 0022_im_stream_frame_detail
-- engine: postgres
-- module: sdkwork-im
-- purpose: Expand im_stream_frames with the scoped 1:1 payload detail row and
--   backfill existing frame payloads while keeping the legacy hot-row payload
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

CREATE TABLE IF NOT EXISTS im_stream_frames_detail (
    tenant_id TEXT NOT NULL,
    organization_id TEXT NOT NULL DEFAULT '0',
    stream_id TEXT NOT NULL,
    frame_seq BIGINT NOT NULL CHECK (frame_seq > 0),
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT pk_im_stream_frames_detail
        PRIMARY KEY (tenant_id, organization_id, stream_id, frame_seq),
    CONSTRAINT fk_im_stream_frames_detail_frame
        FOREIGN KEY (tenant_id, organization_id, stream_id, frame_seq)
        REFERENCES im_stream_frames (tenant_id, organization_id, stream_id, frame_seq)
        ON DELETE CASCADE,
    CONSTRAINT chk_im_stream_frames_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 1048576
    )
);

INSERT INTO im_stream_frames_detail (
    tenant_id,
    organization_id,
    stream_id,
    frame_seq,
    payload_json,
    created_at
)
SELECT
    frame.tenant_id,
    frame.organization_id,
    frame.stream_id,
    frame.frame_seq,
    frame.payload_json,
    frame.created_at
FROM im_stream_frames AS frame
WHERE NOT EXISTS (
    SELECT 1
    FROM im_stream_frames_detail AS detail
    WHERE detail.tenant_id = frame.tenant_id
      AND detail.organization_id = frame.organization_id
      AND detail.stream_id = frame.stream_id
      AND detail.frame_seq = frame.frame_seq
)
ON CONFLICT (tenant_id, organization_id, stream_id, frame_seq) DO NOTHING;

COMMIT;
