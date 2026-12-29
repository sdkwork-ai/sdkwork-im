#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(
  path.join(ROOT, 'database/ddl/baseline/postgres/0001_im_baseline.sql'),
  'utf8',
);
const up = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0047_im_cloud_usage_summary_index.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0047_im_cloud_usage_summary_index.down.sql'),
  'utf8',
);
const summaryIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_cloud_usage_records_summary\s+ON im_cloud_usage_records\s+\(tenant_id, organization_id, application_id, environment, period, metric\)\s+INCLUDE \(quantity\);/u;
assert.ok(
  !baseline.includes('idx_im_cloud_usage_records_metric'),
  'baseline must not keep the metric-first usage index',
);
assert.match(baseline, summaryIndex, 'baseline must define the usage summary covering index');
assert.match(
  up,
  /DROP INDEX CONCURRENTLY IF EXISTS idx_im_cloud_usage_records_metric;/u,
);
assert.match(up, summaryIndex);
assert.match(
  down,
  /DROP INDEX CONCURRENTLY IF EXISTS idx_im_cloud_usage_records_summary;/u,
);
assert.match(
  down,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_cloud_usage_records_metric\s+ON im_cloud_usage_records\s+\(tenant_id, organization_id, application_id, environment, metric, period\);/u,
);
process.stdout.write('0047_im_cloud_usage_summary_index-indexes.contract.test.mjs passed\n');
