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
  path.join(ROOT, 'database/migrations/postgres/0035_im_claim_queue_indexes.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0035_im_claim_queue_indexes.down.sql'),
  'utf8',
);
assert.match(
  baseline,
  /CREATE INDEX IF NOT EXISTS idx_im_outbox_events_claim_domain\s+ON im_outbox_events \(tenant_id, organization_id, aggregate_type, available_at, outbox_id\)\s+WHERE publish_status = 'pending';/u,
  'baseline missing outbox claim-domain index',
);
assert.match(
  baseline,
  /CREATE INDEX IF NOT EXISTS idx_im_notification_tasks_claim\s+ON im_notification_tasks \(available_at, notification_id\)\s+WHERE notification_status = 'requested';/u,
  'baseline notification claim index must use (available_at, notification_id) order',
);
assert.match(
  up,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_outbox_events_claim_domain\s+ON im_outbox_events \(tenant_id, organization_id, aggregate_type, available_at, outbox_id\)\s+WHERE publish_status = 'pending';/u,
);
assert.match(up, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_notification_tasks_claim;/u);
assert.match(
  up,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_notification_tasks_claim\s+ON im_notification_tasks \(available_at, notification_id\)\s+WHERE notification_status = 'requested';/u,
);
assert.match(down, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_outbox_events_claim_domain;/u);
assert.match(down, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_notification_tasks_claim;/u);
assert.match(
  down,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_notification_tasks_claim\s+ON im_notification_tasks \(notification_status, available_at\)\s+WHERE notification_status = 'requested';/u,
);
process.stdout.write('0035_im_claim_queue_indexes-indexes.contract.test.mjs passed\n');
