#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const localUp = read('database/migrations/postgres/0078_im_agent_dispatch_claim_page_index.up.sql');
const localDown = read('database/migrations/postgres/0078_im_agent_dispatch_claim_page_index.down.sql');
const globalUp = read('database/migrations/postgres/0079_im_agent_dispatch_global_claim_page_index.up.sql');
const globalDown = read('database/migrations/postgres/0079_im_agent_dispatch_global_claim_page_index.down.sql');
const localIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_agent_dispatch_claim_page\s+ON im_agent_dispatch \([\s\S]*?tenant_id, organization_id, next_attempt_at,\s+lease_expires_at NULLS FIRST, id\s*\)\s+WHERE status IN \(0, 1, 2, 3, 5\) AND attempt_count < max_attempts;/u;
const globalIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_agent_dispatch_global_claim_page\s+ON im_agent_dispatch \([\s\S]*?next_attempt_at, lease_expires_at NULLS FIRST, id\s*\)\s+WHERE status IN \(0, 1, 2, 3, 5\) AND attempt_count < max_attempts;/u;
assert.match(baseline, localIndex);
assert.match(baseline, globalIndex);
assert.match(localUp, localIndex);
assert.match(globalUp, globalIndex);
assert.match(localDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_agent_dispatch_claim_page;/u);
assert.match(globalDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_agent_dispatch_global_claim_page;/u);
process.stdout.write('0078_im_agent_dispatch_claim_page_indexes.contract.test.mjs passed\n');
