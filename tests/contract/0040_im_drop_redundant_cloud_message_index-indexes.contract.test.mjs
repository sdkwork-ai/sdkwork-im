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
  path.join(ROOT, 'database/migrations/postgres/0040_im_drop_redundant_cloud_message_index.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0040_im_drop_redundant_cloud_message_index.down.sql'),
  'utf8',
);
assert.ok(
  !baseline.includes('CREATE INDEX IF NOT EXISTS idx_im_cloud_messages_conversation'),
  'baseline must not recreate the redundant cloud message conversation index',
);
assert.match(
  baseline,
  /PRIMARY KEY \(\s*tenant_id, organization_id, application_id, environment, conversation_id, message_seq\s*\)/u,
);
assert.match(up, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_cloud_messages_conversation;/u);
assert.match(
  down,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_cloud_messages_conversation\s+ON im_cloud_messages\s+\(tenant_id, organization_id, application_id, environment, conversation_id,\s+message_seq DESC\);/u,
);
process.stdout.write('0040_im_drop_redundant_cloud_message_index-indexes.contract.test.mjs passed\n');
