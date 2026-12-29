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
  path.join(ROOT, 'database/migrations/postgres/0043_im_drop_redundant_channel_access_index.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0043_im_drop_redundant_channel_access_index.down.sql'),
  'utf8',
);
assert.ok(
  !baseline.includes('CREATE INDEX IF NOT EXISTS idx_im_channel_access_rules_channel'),
  'baseline must not recreate the redundant channel access-rule index',
);
assert.match(
  baseline,
  /CONSTRAINT uk_im_channel_access_rules_target UNIQUE \(tenant_id, organization_id, channel_id, rule_type, principal_kind, principal_id, permission\)/u,
);
assert.match(up, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_channel_access_rules_channel;/u);
assert.match(
  down,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_channel_access_rules_channel\s+ON im_channel_access_rules \(tenant_id, organization_id, channel_id, rule_type\);/u,
);
process.stdout.write('0043_im_drop_redundant_channel_access_index-indexes.contract.test.mjs passed\n');
