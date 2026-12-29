#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0053_im_realtime_subscription_detail.up.sql');
const down = read('database/migrations/postgres/0053_im_realtime_subscription_detail.down.sql');
const contracts = read('crates/im-postgres-realtime-contracts/src/lib.rs');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_realtime_subscriptions_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, client_route_scope_key\)\s+REFERENCES im_realtime_subscriptions \(tenant_id, organization_id, client_route_scope_key\)\s+ON DELETE CASCADE[\s\S]*?octet_length\(subscriptions_json::text\) <= 65536/u,
  'baseline must define the scoped realtime subscription detail table with its payload budget',
);
assert.ok(up.includes('FROM im_realtime_subscriptions AS subscription'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, client_route_scope_key) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_realtime_subscriptions_detail'));
assert.match(
  contracts,
  /pub const UPSERT_REALTIME_SUBSCRIPTION_SQL: &str = r#"[\s\S]*?insert into im_realtime_subscriptions_detail/u,
  'subscription upsert must dual-write the payload detail row in one statement',
);
assert.match(
  contracts,
  /pub const LOAD_REALTIME_SUBSCRIPTION_SQL: &str = r#"[\s\S]*?inner join im_realtime_subscriptions_detail as detail/u,
  'single subscription reads must join the payload detail row',
);
assert.match(
  contracts,
  /pub const LOAD_MATCHING_REALTIME_SUBSCRIPTIONS_SQL: &str = r#"[\s\S]*?inner join im_realtime_subscriptions_detail detail/u,
  'matching subscription reads must join the payload detail row',
);
process.stdout.write('0053_im_realtime_subscription_detail.contract.test.mjs passed\n');
