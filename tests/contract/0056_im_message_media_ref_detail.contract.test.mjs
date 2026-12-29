#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0056_im_message_media_ref_detail.up.sql');
const down = read('database/migrations/postgres/0056_im_message_media_ref_detail.down.sql');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_message_media_refs_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, conversation_id, message_seq, part_index\)\s+REFERENCES im_message_media_refs \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(media_resource_snapshot::text\) <= 65536/u,
  'baseline must define the scoped message media snapshot detail table with its budget',
);
assert.ok(up.includes('FROM im_message_media_refs AS media'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, conversation_id, message_seq, part_index) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_message_media_refs_detail'));
process.stdout.write('0056_im_message_media_ref_detail.contract.test.mjs passed\n');
