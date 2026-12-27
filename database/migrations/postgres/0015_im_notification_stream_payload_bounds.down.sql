-- sdkwork:migration-down
-- id: 0015_im_notification_stream_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Restore the stream-frame stream_seq index and remove the
--   notification/stream payload bounds added by 0015.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE INDEX IF NOT EXISTS idx_im_stream_frames_stream_seq
    ON im_stream_frames (tenant_id, organization_id, stream_id, frame_seq);

ALTER TABLE im_notification_tasks
    DROP CONSTRAINT IF EXISTS chk_im_notification_tasks_title_size;

ALTER TABLE im_notification_tasks
    DROP CONSTRAINT IF EXISTS chk_im_notification_tasks_body_size;

ALTER TABLE im_notification_tasks
    DROP CONSTRAINT IF EXISTS chk_im_notification_tasks_payload_size;

ALTER TABLE im_stream_sessions
    DROP CONSTRAINT IF EXISTS chk_im_stream_sessions_payload_size;

ALTER TABLE im_stream_frames
    DROP CONSTRAINT IF EXISTS chk_im_stream_frames_payload_size;

COMMIT;
