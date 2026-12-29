-- sdkwork:migration
-- id: 0061_im_invitation_target_page_index
-- engine: postgres
-- module: im
-- purpose: Build the invitation target list page index with exact
--   (created_at DESC, invitation_id DESC) keyset order. The old target index
--   only covered target/status and could not serve keyset ordering. The new
--   index is built before the old one is dropped in 0062.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_invitations_target_page
    ON im_invitations (
        tenant_id, organization_id, target_type, target_id,
        created_at DESC, invitation_id DESC
    );
