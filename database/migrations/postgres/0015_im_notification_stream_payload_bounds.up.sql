-- sdkwork:migration
-- id: 0015_im_notification_stream_payload_bounds
-- engine: postgres
-- module: sdkwork-im
-- purpose: Enforce the application byte bounds on notification tasks and
--   streaming session/frame payloads, and drop the redundant stream-frame
--   index whose columns exactly duplicate the primary key. Bounds fail closed
--   before oversized JSONB is stored; dropping the duplicate index reduces
--   write amplification on the high-volume frame append path.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: table for constraint attachment; SHARE UPDATE EXCLUSIVE for validation/index drop
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_notification_tasks_title_size'
          AND conrelid = 'im_notification_tasks'::regclass
    ) THEN
        ALTER TABLE im_notification_tasks
            ADD CONSTRAINT chk_im_notification_tasks_title_size
            CHECK (title IS NULL OR octet_length(title) <= 8192) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_notification_tasks_body_size'
          AND conrelid = 'im_notification_tasks'::regclass
    ) THEN
        ALTER TABLE im_notification_tasks
            ADD CONSTRAINT chk_im_notification_tasks_body_size
            CHECK (body IS NULL OR octet_length(body) <= 65536) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_notification_tasks_payload_size'
          AND conrelid = 'im_notification_tasks'::regclass
    ) THEN
        ALTER TABLE im_notification_tasks
            ADD CONSTRAINT chk_im_notification_tasks_payload_size
            CHECK (octet_length(payload_json::text) <= 262144) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_stream_sessions_payload_size'
          AND conrelid = 'im_stream_sessions'::regclass
    ) THEN
        ALTER TABLE im_stream_sessions
            ADD CONSTRAINT chk_im_stream_sessions_payload_size
            CHECK (octet_length(payload_json::text) <= 65536) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_stream_frames_payload_size'
          AND conrelid = 'im_stream_frames'::regclass
    ) THEN
        ALTER TABLE im_stream_frames
            ADD CONSTRAINT chk_im_stream_frames_payload_size
            CHECK (octet_length(payload_json::text) <= 1048576) NOT VALID;
    END IF;
END
$$;

DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_notification_tasks_title_size'
          AND conrelid = 'im_notification_tasks'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE im_notification_tasks
            VALIDATE CONSTRAINT chk_im_notification_tasks_title_size;
    END IF;

    IF EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_notification_tasks_body_size'
          AND conrelid = 'im_notification_tasks'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE im_notification_tasks
            VALIDATE CONSTRAINT chk_im_notification_tasks_body_size;
    END IF;

    IF EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_notification_tasks_payload_size'
          AND conrelid = 'im_notification_tasks'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE im_notification_tasks
            VALIDATE CONSTRAINT chk_im_notification_tasks_payload_size;
    END IF;

    IF EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_stream_sessions_payload_size'
          AND conrelid = 'im_stream_sessions'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE im_stream_sessions
            VALIDATE CONSTRAINT chk_im_stream_sessions_payload_size;
    END IF;

    IF EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'chk_im_stream_frames_payload_size'
          AND conrelid = 'im_stream_frames'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE im_stream_frames
            VALIDATE CONSTRAINT chk_im_stream_frames_payload_size;
    END IF;
END
$$;

DROP INDEX IF EXISTS idx_im_stream_frames_stream_seq;

COMMIT;
