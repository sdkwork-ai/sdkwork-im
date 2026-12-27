-- sdkwork:migration-down
-- id: 0018_im_audit_recorded_at_timestamptz
-- engine: postgres
-- module: sdkwork-im
-- reversible: true
-- rollback: down-migration
-- purpose: Restore the legacy TEXT recorded_at column on im_audit_records.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '300s';

ALTER TABLE im_audit_records
    ALTER COLUMN recorded_at TYPE TEXT
    USING to_char(recorded_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS.MS"Z"');

COMMIT;
