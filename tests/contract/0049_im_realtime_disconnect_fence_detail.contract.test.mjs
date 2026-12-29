#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0049_im_realtime_disconnect_fence_detail.up.sql');
const down = read('database/migrations/postgres/0049_im_realtime_disconnect_fence_detail.down.sql');
const contracts = read('crates/im-postgres-realtime-contracts/src/lib.rs');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_realtime_disconnect_fences_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, principal_kind, principal_id, device_id\)\s+REFERENCES im_realtime_disconnect_fences \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(payload_json::text\) <= 16384/u,
  'baseline must define the scoped disconnect fence detail table with its payload budget',
);
assert.ok(up.includes('FROM im_realtime_disconnect_fences AS fence'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, device_id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_realtime_disconnect_fences_detail'));
assert.match(
  contracts,
  /pub const UPSERT_REALTIME_DISCONNECT_FENCE_SQL: &str = r#"[\s\S]*?insert into im_realtime_disconnect_fences_detail/u,
  'disconnect fence upsert must dual-write the payload detail row in one statement',
);
process.stdout.write('0049_im_realtime_disconnect_fence_detail.contract.test.mjs passed\n');
