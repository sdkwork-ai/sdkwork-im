#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0077_im_space_member_user_page_index.up.sql');
const down = read('database/migrations/postgres/0077_im_space_member_user_page_index.down.sql');
const pattern =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_space_members_user_page\s+ON im_space_members \([\s\S]*?user_id, joined_at DESC, space_id\s*\);/u;
assert.match(baseline, pattern);
assert.match(up, pattern);
assert.match(down, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_space_members_user_page;/u);
process.stdout.write('0077_im_space_member_user_page_index.contract.test.mjs passed\n');
