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
  path.join(ROOT, 'database/migrations/postgres/0045_im_cloud_usage_detail.up.sql'),
  'utf8',
);
const down = readFileSync(
  path.join(ROOT, 'database/migrations/postgres/0045_im_cloud_usage_detail.down.sql'),
  'utf8',
);
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_usage_records_detail \([\s\S]*?FOREIGN KEY \(\s*tenant_id, organization_id, application_id, environment, usage_id\s*\) REFERENCES im_cloud_usage_records \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(metadata_json::text\) <= 65536/u,
  'baseline must define the scoped usage metadata detail table with its budget',
);
assert.ok(
  up.includes('FROM im_cloud_usage_records AS usage'),
  'usage detail migration must backfill existing metadata rows',
);
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, application_id, environment, usage_id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_cloud_usage_records_detail'));
assert.match(
  readFileSync(path.join(ROOT, 'services/im-cloud-service/src/metering.rs'), 'utf8'),
  /WITH inserted AS \([\s\S]*?INSERT INTO im_cloud_usage_records_detail/u,
  'usage writes must dual-write the metadata detail row in one statement',
);
process.stdout.write('0045_im_cloud_usage_detail.contract.test.mjs passed\n');
