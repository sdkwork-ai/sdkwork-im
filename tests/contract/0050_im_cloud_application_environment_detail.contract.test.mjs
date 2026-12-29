#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0050_im_cloud_application_environment_detail.up.sql');
const down = read('database/migrations/postgres/0050_im_cloud_application_environment_detail.down.sql');
const application = read('services/im-cloud-service/src/application.rs');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_application_environments_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, application_id, environment\)\s+REFERENCES im_cloud_application_environments \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(settings_json::text\) <= 65536/u,
  'baseline must define the scoped environment settings detail table with its budget',
);
assert.ok(up.includes('FROM im_cloud_application_environments AS environment_row'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, application_id, environment) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_cloud_application_environments_detail'));
assert.match(
  application,
  /WITH inserted AS \([\s\S]*?INSERT INTO im_cloud_application_environments_detail/u,
  'environment creation must dual-write the settings detail row in one statement',
);
assert.match(
  application,
  /INNER JOIN im_cloud_application_environments_detail AS detail/u,
  'environment reads must join the settings detail row',
);
process.stdout.write('0050_im_cloud_application_environment_detail.contract.test.mjs passed\n');
