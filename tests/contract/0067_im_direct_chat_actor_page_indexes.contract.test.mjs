#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const leftUp = read('database/migrations/postgres/0067_im_direct_chat_left_actor_page_index.up.sql');
const leftDown = read('database/migrations/postgres/0067_im_direct_chat_left_actor_page_index.down.sql');
const rightUp = read('database/migrations/postgres/0068_im_direct_chat_right_actor_page_index.up.sql');
const rightDown = read('database/migrations/postgres/0068_im_direct_chat_right_actor_page_index.down.sql');
const leftIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_direct_chats_left_actor_page\s+ON im_direct_chats \([\s\S]*?left_actor_id, status,\s+updated_at DESC, direct_chat_id DESC\s*\);/u;
const rightIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_direct_chats_right_actor_page\s+ON im_direct_chats \([\s\S]*?right_actor_id, status,\s+updated_at DESC, direct_chat_id DESC\s*\);/u;
assert.match(baseline, leftIndex);
assert.match(baseline, rightIndex);
assert.match(leftUp, leftIndex);
assert.match(rightUp, rightIndex);
assert.match(leftDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_direct_chats_left_actor_page;/u);
assert.match(rightDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_direct_chats_right_actor_page;/u);
process.stdout.write('0067_im_direct_chat_actor_page_indexes.contract.test.mjs passed\n');
