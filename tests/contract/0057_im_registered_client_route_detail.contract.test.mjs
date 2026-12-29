#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0057_im_registered_client_route_detail.up.sql');
const down = read('database/migrations/postgres/0057_im_registered_client_route_detail.down.sql');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_registered_client_routes_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, principal_kind, principal_id, device_id\)\s+REFERENCES im_registered_client_routes \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(payload_json::text\) <= 65536/u,
  'baseline must define the scoped registered client route detail table with its payload budget',
);
assert.ok(up.includes('FROM im_registered_client_routes AS route'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, principal_kind, principal_id, device_id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_registered_client_routes_detail'));
process.stdout.write('0057_im_registered_client_route_detail.contract.test.mjs passed\n');
