#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const createUp = read('database/migrations/postgres/0061_im_invitation_target_page_index.up.sql');
const createDown = read('database/migrations/postgres/0061_im_invitation_target_page_index.down.sql');
const dropUp = read('database/migrations/postgres/0062_im_drop_old_invitation_target_index.up.sql');
const dropDown = read('database/migrations/postgres/0062_im_drop_old_invitation_target_index.down.sql');
const pageIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_invitations_target_page\s+ON im_invitations \([\s\S]*?created_at DESC, invitation_id DESC\s*\);/u;
assert.ok(!baseline.includes('idx_im_invitations_target\n'));
assert.ok(!baseline.includes('idx_im_invitations_target '));
assert.match(baseline, pageIndex);
assert.match(createUp, pageIndex);
assert.match(createDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_invitations_target_page;/u);
assert.match(dropUp, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_invitations_target;/u);
assert.match(
  dropDown,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_invitations_target\s+ON im_invitations \(tenant_id, organization_id, target_type, target_id, status\);/u,
);
process.stdout.write('0061_im_invitation_target_page_index-indexes.contract.test.mjs passed\n');
