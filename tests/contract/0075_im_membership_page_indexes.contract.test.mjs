#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const spaceUp = read('database/migrations/postgres/0075_im_space_member_page_index.up.sql');
const spaceDown = read('database/migrations/postgres/0075_im_space_member_page_index.down.sql');
const groupUp = read('database/migrations/postgres/0076_im_group_member_page_index.up.sql');
const groupDown = read('database/migrations/postgres/0076_im_group_member_page_index.down.sql');
const spaceIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_space_members_space_page\s+ON im_space_members \([\s\S]*?joined_at ASC, user_id ASC\s*\);/u;
const groupIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_group_members_group_page\s+ON im_group_members \([\s\S]*?joined_at ASC, user_id ASC\s*\);/u;
assert.match(baseline, spaceIndex);
assert.match(baseline, groupIndex);
assert.match(spaceUp, spaceIndex);
assert.match(groupUp, groupIndex);
assert.match(spaceDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_space_members_space_page;/u);
assert.match(groupDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_group_members_group_page;/u);
process.stdout.write('0075_im_membership_page_indexes.contract.test.mjs passed\n');
