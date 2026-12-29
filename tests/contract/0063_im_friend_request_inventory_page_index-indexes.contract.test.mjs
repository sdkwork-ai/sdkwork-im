#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const targetUp = read('database/migrations/postgres/0063_im_friend_request_target_inventory_page_index.up.sql');
const targetDown = read('database/migrations/postgres/0063_im_friend_request_target_inventory_page_index.down.sql');
const requesterUp = read('database/migrations/postgres/0064_im_friend_request_requester_inventory_page_index.up.sql');
const requesterDown = read('database/migrations/postgres/0064_im_friend_request_requester_inventory_page_index.down.sql');
const targetIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_friend_requests_target_inventory_page\s+ON im_friend_requests \([\s\S]*?updated_at DESC, created_at DESC, request_id ASC\s*\);/u;
const requesterIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_friend_requests_requester_inventory_page\s+ON im_friend_requests \([\s\S]*?updated_at DESC, created_at DESC, request_id ASC\s*\);/u;
assert.match(baseline, targetIndex);
assert.match(baseline, requesterIndex);
assert.match(targetUp, targetIndex);
assert.match(requesterUp, requesterIndex);
assert.match(targetDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_friend_requests_target_inventory_page;/u);
assert.match(requesterDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_friend_requests_requester_inventory_page;/u);
process.stdout.write('0063_im_friend_request_inventory_page_index-indexes.contract.test.mjs passed\n');
