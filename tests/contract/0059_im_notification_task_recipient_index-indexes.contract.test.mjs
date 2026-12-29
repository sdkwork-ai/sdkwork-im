#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const createUp = read('database/migrations/postgres/0059_im_notification_task_recipient_index.up.sql');
const createDown = read('database/migrations/postgres/0059_im_notification_task_recipient_index.down.sql');
const dropUp = read('database/migrations/postgres/0060_im_drop_old_notification_recipient_index.up.sql');
const dropDown = read('database/migrations/postgres/0060_im_drop_old_notification_recipient_index.down.sql');
const pageIndex =
  /CREATE INDEX (?:CONCURRENTLY )?IF NOT EXISTS idx_im_notification_tasks_recipient_page\s+ON im_notification_tasks \([\s\S]*?updated_at DESC, notification_id DESC\s*\);/u;
assert.ok(!baseline.includes('idx_im_notification_tasks_recipient_updated'));
assert.match(baseline, pageIndex);
assert.match(createUp, pageIndex);
assert.match(createDown, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_notification_tasks_recipient_page;/u);
assert.match(dropUp, /DROP INDEX CONCURRENTLY IF EXISTS idx_im_notification_tasks_recipient_updated;/u);
assert.match(
  dropDown,
  /CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_notification_tasks_recipient_updated\s+ON im_notification_tasks \([\s\S]*?updated_at DESC, notification_id\s*\);/u,
);
process.stdout.write('0059_im_notification_task_recipient_index-indexes.contract.test.mjs passed\n');
