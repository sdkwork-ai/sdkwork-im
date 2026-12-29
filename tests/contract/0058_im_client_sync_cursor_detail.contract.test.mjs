#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0058_im_client_sync_cursor_detail.up.sql');
const down = read('database/migrations/postgres/0058_im_client_sync_cursor_detail.down.sql');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_client_sync_cursors_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, principal_kind, principal_id, device_id\)\s+REFERENCES im_client_sync_cursors \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(payload_json::text\) <= 65536/u,
  'baseline must define the scoped client sync cursor detail table with its payload budget',
);
assert.ok(up.includes('FROM im_client_sync_cursors AS cursor'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, device_id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_client_sync_cursors_detail'));
process.stdout.write('0058_im_client_sync_cursor_detail.contract.test.mjs passed\n');
