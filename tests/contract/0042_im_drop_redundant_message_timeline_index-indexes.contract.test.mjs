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
  path.join(ROOT, 'database/migrations/postgres/0042_im_drop_redundant_message_timeline_index.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0042_im_drop_redundant_message_timeline_index.down.sql'),
  'utf8',
);
assert.ok(
  !baseline.includes('CREATE INDEX IF NOT EXISTS idx_im_messages_tenant_conv_seq'),
  'baseline must not recreate the redundant message timeline index',
);
assert.match(
  baseline,
  /CONSTRAINT pk_im_conversation_messages PRIMARY KEY \(tenant_id, organization_id, conversation_id, message_seq\)/u,
);
assert.match(up, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_messages_tenant_conv_seq;/u);
assert.match(
  down,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_messages_tenant_conv_seq\s+ON im_conversation_messages \(tenant_id, organization_id, conversation_id, message_seq DESC\);/u,
);
process.stdout.write('0042_im_drop_redundant_message_timeline_index-indexes.contract.test.mjs passed\n');
