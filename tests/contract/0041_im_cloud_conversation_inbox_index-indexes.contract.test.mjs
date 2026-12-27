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
  path.join(ROOT, 'database/migrations/postgres/0041_im_cloud_conversation_inbox_index.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0041_im_cloud_conversation_inbox_index.down.sql'),
  'utf8',
);
const pattern =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_cloud_conversations_active_inbox\s+ON im_cloud_conversations\s+\(tenant_id, organization_id, application_id, environment,\s+last_message_at DESC NULLS LAST, conversation_id DESC\)\s+WHERE status = 'active';/u;
assert.match(baseline, pattern, 'baseline must define the active conversation inbox index');
assert.match(up, pattern, 'up migration must create the active conversation inbox index concurrently');
assert.match(down, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_cloud_conversations_active_inbox;/u);
process.stdout.write('0041_im_cloud_conversation_inbox_index-indexes.contract.test.mjs passed\n');
