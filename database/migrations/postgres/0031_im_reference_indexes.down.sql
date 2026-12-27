-- sdkwork:migration
-- id: 0031_im_reference_indexes
-- engine: postgres
-- module: im
-- purpose: Revert the reference/tenant supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_commit_journal_detail_tenant_scope;
DROP INDEX CONCURRENTLY IF EXISTS idx_im_message_reactions_tenant_id_organization_id_message_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_im_message_pins_tenant_id_organization_id_message_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_im_agent_dispatch_tenant_id_organization_id_binding_id;
