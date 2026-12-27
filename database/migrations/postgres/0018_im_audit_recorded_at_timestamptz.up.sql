-- sdkwork:migration
-- id: 0018_im_audit_recorded_at_timestamptz
-- engine: postgres
-- module: sdkwork-im
-- purpose: Replace the legacy TEXT recorded_at column on im_audit_records
--   with TIMESTAMPTZ. Existing RFC3339 text instants are parsed explicitly and
--   blank values are quarantined to CURRENT_TIMESTAMP rather than failing
--   schema convergence.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: table rewrite for the type change
-- lock_timeout: 5s
-- statement_timeout: 300s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '300s';

DO $$
DECLARE
    column_type text;
BEGIN
    SELECT data_type INTO column_type
    FROM information_schema.columns
    WHERE table_schema = current_schema()
      AND table_name = 'im_audit_records'
      AND column_name = 'recorded_at';

    IF column_type IS DISTINCT FROM 'timestamp with time zone' THEN
        ALTER TABLE im_audit_records
            ALTER COLUMN recorded_at TYPE TIMESTAMPTZ
            USING COALESCE(NULLIF(BTRIM(recorded_at::text), '')::timestamptz, CURRENT_TIMESTAMP);
    END IF;
END
$$;

ALTER TABLE im_audit_records
    ALTER COLUMN recorded_at SET NOT NULL;

COMMIT;
