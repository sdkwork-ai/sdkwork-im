-- sdkwork:migration
-- id: 0079_im_agent_dispatch_global_claim_page_index
-- engine: postgres
-- module: im
-- purpose: Add a cross-organization dispatch claim page index matching
--   (next_attempt_at, lease_expires_at NULLS FIRST, id) so the privileged
--   global worker claim does not fall back to a full table scan.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_agent_dispatch_global_claim_page
    ON im_agent_dispatch (
        next_attempt_at, lease_expires_at NULLS FIRST, id
    )
    WHERE status IN (0, 1, 2, 3, 5) AND attempt_count < max_attempts;
