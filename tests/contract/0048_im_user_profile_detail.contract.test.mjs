#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0048_im_user_profile_detail.up.sql');
const down = read('database/migrations/postgres/0048_im_user_profile_detail.down.sql');
const profileStore = read('adapters/social-postgres/src/user_profile_store.rs');
const userDirectory = read('services/social-service/src/user_directory.rs');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_user_profiles_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, user_id\)\s+REFERENCES im_user_profiles \(tenant_id, organization_id, user_id\)\s+ON DELETE CASCADE[\s\S]*?octet_length\(im_notification_prefs::text\) <= 65536[\s\S]*?octet_length\(im_mute_settings::text\) <= 65536[\s\S]*?octet_length\(im_privacy_settings::text\) <= 65536/u,
  'baseline must define the scoped profile detail table with its payload budgets',
);
assert.ok(up.includes('FROM im_user_profiles AS profile'));
assert.ok(up.includes('ON CONFLICT (tenant_id, organization_id, user_id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_user_profiles_detail'));
assert.match(
  profileStore,
  /WITH upserted AS \([\s\S]*?INSERT INTO im_user_profiles_detail/u,
  'profile upsert must dual-write the detail row in one statement',
);
assert.match(
  profileStore,
  /INNER JOIN im_user_profiles_detail AS detail/u,
  'single profile reads must join the detail row',
);
assert.match(
  userDirectory,
  /LEFT JOIN im_user_profiles_detail AS detail/u,
  'privacy lookup must read the detail row',
);
assert.match(
  userDirectory,
  /target_user_profile_detail_missing/u,
  'missing profile detail must fail closed rather than defaulting permissively',
);
process.stdout.write('0048_im_user_profile_detail.contract.test.mjs passed\n');
