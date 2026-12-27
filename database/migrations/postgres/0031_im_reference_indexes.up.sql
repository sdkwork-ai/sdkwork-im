-- sdkwork:migration
-- id: 0031_im_reference_indexes
-- engine: postgres
-- module: im
-- purpose: Add leading supporting indexes for reference/foreign-key columns
--   and tenant-leading indexes for tenant-scoped tables without one
--   (DATABASE_SPEC.md sections 10.1 and 10.2, DB180).
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_commit_journal_detail_tenant_scope
    ON im_commit_journal_detail (tenant_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_message_reactions_tenant_id_organization_id_message_id
    ON im_message_reactions (tenant_id, organization_id, message_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_message_pins_tenant_id_organization_id_message_id
    ON im_message_pins (tenant_id, organization_id, message_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_agent_dispatch_tenant_id_organization_id_binding_id
    ON im_agent_dispatch (tenant_id, organization_id, binding_id);
