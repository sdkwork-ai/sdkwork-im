#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const linkCreateUp = read('database/migrations/postgres/0071_im_external_member_link_connection_page_index.up.sql');
const linkCreateDown = read('database/migrations/postgres/0071_im_external_member_link_connection_page_index.down.sql');
const linkDropUp = read('database/migrations/postgres/0072_im_drop_old_external_member_link_connection_index.up.sql');
const policyCreateUp = read('database/migrations/postgres/0073_im_shared_channel_policy_connection_page_index.up.sql');
const policyDropUp = read('database/migrations/postgres/0074_im_drop_old_shared_channel_policy_connection_index.up.sql');
const linkIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_external_member_links_connection_page\s+ON im_external_member_links \([\s\S]*?linked_at DESC, link_id DESC\s*\);/u;
const policyIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_shared_channel_policies_connection_page\s+ON im_shared_channel_policies \([\s\S]*?applied_at DESC, policy_id DESC\s*\);/u;
assert.ok(!baseline.includes('CREATE INDEX IF NOT EXISTS idx_im_external_member_links_connection\n'));
assert.ok(!baseline.includes('CREATE INDEX IF NOT EXISTS idx_im_shared_channel_policies_connection\n'));
assert.match(baseline, linkIndex);
assert.match(baseline, policyIndex);
assert.match(linkCreateUp, linkIndex);
assert.match(policyCreateUp, policyIndex);
assert.match(linkCreateDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_external_member_links_connection_page;/u);
assert.match(linkDropUp, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_external_member_links_connection;/u);
assert.match(policyDropUp, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_shared_channel_policies_connection;/u);
process.stdout.write('0071_im_social_connection_page_indexes.contract.test.mjs passed\n');
