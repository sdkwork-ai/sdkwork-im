-- sdkwork:migration-down
-- id: 0047_im_cloud_usage_summary_index
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE/DROP INDEX CONCURRENTLY)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_cloud_usage_records_summary;
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_cloud_usage_records_metric
    ON im_cloud_usage_records
        (tenant_id, organization_id, application_id, environment, metric, period);
