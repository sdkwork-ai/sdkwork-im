-- sdkwork:migration
-- id: 0019_im_cloud_messages_retention_scan
-- engine: postgres
-- module: sdkwork-im
-- purpose: Add the partial retention-expiry scan index required for bounded
--   IM Cloud message purge jobs, mirroring the standard IM retention scan
--   indexes. The existing conversation timeline index leads with tenant and
--   organization scope and cannot serve a cross-tenant retention sweep.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while the partial index is created
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE INDEX IF NOT EXISTS idx_im_cloud_messages_retention_scan
    ON im_cloud_messages (retention_until)
    WHERE retention_until IS NOT NULL;

COMMIT;
