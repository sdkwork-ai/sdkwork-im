#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0051_im_cloud_conversation_settings_detail.up.sql');
const down = read('database/migrations/postgres/0051_im_cloud_conversation_settings_detail.down.sql');
const messaging = read('services/im-cloud-service/src/messaging.rs');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_conversations_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, application_id, environment, conversation_id\)\s+REFERENCES im_cloud_conversations \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(settings_json::text\) <= 65536/u,
  'baseline must define the scoped conversation settings detail table with its budget',
);
assert.ok(up.includes('FROM im_cloud_conversations AS conversation'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, application_id, environment, conversation_id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_cloud_conversations_detail'));
assert.equal(
  (messaging.match(/INSERT INTO im_cloud_conversations_detail/gu) ?? []).length,
  2,
  'direct and group conversation creation must both dual-write the settings detail row',
);
process.stdout.write('0051_im_cloud_conversation_settings_detail.contract.test.mjs passed\n');
