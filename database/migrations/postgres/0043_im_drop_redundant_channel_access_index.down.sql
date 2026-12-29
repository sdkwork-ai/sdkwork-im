-- sdkwork:migration-down
-- id: 0043_im_drop_redundant_channel_access_index
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_channel_access_rules_channel
    ON im_channel_access_rules (tenant_id, organization_id, channel_id, rule_type);
