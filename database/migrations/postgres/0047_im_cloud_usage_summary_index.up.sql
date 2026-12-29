-- sdkwork:migration
-- id: 0047_im_cloud_usage_summary_index
-- engine: postgres
-- module: im
-- purpose: Replace the metric-first cloud usage index with a period-first
--   covering index that matches the monthly usage summary query
--   (scope + period equality, grouped by metric, SUM(quantity)). The previous
--   index left period behind metric after the equality scope, so the summary
--   scanned every historical metric row for the application instead of one
--   month.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (CREATE/DROP INDEX CONCURRENTLY)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_im_cloud_usage_records_metric;
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_cloud_usage_records_summary
    ON im_cloud_usage_records
        (tenant_id, organization_id, application_id, environment, period, metric)
    INCLUDE (quantity);
