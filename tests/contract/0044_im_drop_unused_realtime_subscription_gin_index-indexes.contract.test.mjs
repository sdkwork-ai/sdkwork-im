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
  path.join(ROOT, 'database/migrations/postgres/0044_im_drop_unused_realtime_subscription_gin_index.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0044_im_drop_unused_realtime_subscription_gin_index.down.sql'),
  'utf8',
);
assert.ok(
  !baseline.includes('idx_im_realtime_subscriptions_items_gin'),
  'baseline must not declare the unused blanket subscriptions_json GIN index',
);
assert.match(
  baseline,
  /CREATE INDEX IF NOT EXISTS idx_im_realtime_subscriptions_principal\s+ON im_realtime_subscriptions \(tenant_id, organization_id, principal_kind, principal_id, device_id\);/u,
);
assert.match(up, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_realtime_subscriptions_items_gin;/u);
assert.match(
  down,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_realtime_subscriptions_items_gin\s+ON im_realtime_subscriptions USING GIN \(subscriptions_json\);/u,
);
process.stdout.write('0044_im_drop_unused_realtime_subscription_gin_index-indexes.contract.test.mjs passed\n');
