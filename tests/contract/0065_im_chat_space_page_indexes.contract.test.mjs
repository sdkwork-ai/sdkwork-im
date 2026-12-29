#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const groupUp = read('database/migrations/postgres/0065_im_chat_group_space_page_index.up.sql');
const groupDown = read('database/migrations/postgres/0065_im_chat_group_space_page_index.down.sql');
const channelUp = read('database/migrations/postgres/0066_im_chat_channel_space_page_index.up.sql');
const channelDown = read('database/migrations/postgres/0066_im_chat_channel_space_page_index.down.sql');
const groupIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_chat_groups_space_page\s+ON im_chat_groups \([\s\S]*?created_at DESC, group_id DESC\s*\)\s+WHERE space_id IS NOT NULL;/u;
const channelIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_chat_channels_space_page\s+ON im_chat_channels \([\s\S]*?created_at DESC, channel_id DESC\s*\);/u;
assert.match(baseline, groupIndex);
assert.match(baseline, channelIndex);
assert.match(groupUp, groupIndex);
assert.match(channelUp, channelIndex);
assert.match(groupDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_chat_groups_space_page;/u);
assert.match(channelDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_chat_channels_space_page;/u);
process.stdout.write('0065_im_chat_space_page_indexes.contract.test.mjs passed\n');
