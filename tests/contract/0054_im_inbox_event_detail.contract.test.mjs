#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0054_im_inbox_event_detail.up.sql');
const down = read('database/migrations/postgres/0054_im_inbox_event_detail.down.sql');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_inbox_events_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, inbox_id\)\s+REFERENCES im_inbox_events \(tenant_id, organization_id, inbox_id\)\s+ON DELETE CASCADE[\s\S]*?octet_length\(payload_json::text\) <= 1048576/u,
  'baseline must define the scoped inbox event detail table with its payload budget',
);
assert.ok(up.includes('FROM im_inbox_events AS event'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, inbox_id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_inbox_events_detail'));
process.stdout.write('0054_im_inbox_event_detail.contract.test.mjs passed\n');
