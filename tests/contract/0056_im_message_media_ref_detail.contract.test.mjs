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
assert.ok(!baseline.includes('CREATE TABLE IF NOT EXISTS im_message_media_refs_detail'), 'baseline must not recreate retired im_message_media_refs_detail');
assert.ok(up.includes('FROM im_message_media_refs AS media'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, conversation_id, message_seq, part_index) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_message_media_refs_detail'));
process.stdout.write('0056_im_message_media_ref_detail.contract.test.mjs passed\n');
