#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const blockerUp = read('database/migrations/postgres/0069_im_user_block_blocker_page_index.up.sql');
const blockerDown = read('database/migrations/postgres/0069_im_user_block_blocker_page_index.down.sql');
const blockedUp = read('database/migrations/postgres/0070_im_user_block_blocked_page_index.up.sql');
const blockedDown = read('database/migrations/postgres/0070_im_user_block_blocked_page_index.down.sql');
const blockerIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_user_blocks_blocker_page\s+ON im_user_blocks \([\s\S]*?blocker_user_id,\s+created_at DESC, block_id DESC\s*\);/u;
const blockedIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_user_blocks_blocked_page\s+ON im_user_blocks \([\s\S]*?blocked_user_id,\s+created_at DESC, block_id DESC\s*\);/u;
assert.match(baseline, blockerIndex);
assert.match(baseline, blockedIndex);
assert.match(blockerUp, blockerIndex);
assert.match(blockedUp, blockedIndex);
assert.match(blockerDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_user_blocks_blocker_page;/u);
assert.match(blockedDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_user_blocks_blocked_page;/u);
process.stdout.write('0069_im_user_block_page_indexes.contract.test.mjs passed\n');
