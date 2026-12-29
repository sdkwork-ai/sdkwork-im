#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const read = (relative) => readFileSync(path.join(ROOT, relative), 'utf8');
const baseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
const up = read('database/migrations/postgres/0052_im_group_knowledge_launch_ticket_detail.up.sql');
const down = read('database/migrations/postgres/0052_im_group_knowledge_launch_ticket_detail.down.sql');
const knowledgebase = read('services/sdkwork-comms-conversation-service/src/runtime/knowledgebase.rs');
assert.match(
  baseline,
  /CREATE TABLE IF NOT EXISTS im_group_knowledge_launch_tickets_detail \([\s\S]*?FOREIGN KEY \(id\)\s+REFERENCES im_group_knowledge_launch_tickets \(id\)\s+ON DELETE CASCADE[\s\S]*?octet_length\(ticket_ciphertext\) <= 65536/u,
  'baseline must define the launch ticket ciphertext detail table with its budget',
);
assert.ok(up.includes('FROM im_group_knowledge_launch_tickets AS ticket'));
assert.ok(up.includes('ON CONFLICT (id) DO NOTHING'));
assert.ok(down.includes('DROP TABLE IF EXISTS im_group_knowledge_launch_tickets_detail'));
assert.match(
  knowledgebase,
  /with inserted as \([\s\S]*?insert into im_group_knowledge_launch_tickets_detail/u,
  'launch ticket reservation must dual-write the ciphertext detail row in one statement',
);
assert.match(
  knowledgebase,
  /inner join im_group_knowledge_launch_tickets_detail as detail/u,
  'launch ticket reads must join the ciphertext detail row',
);
process.stdout.write('0052_im_group_knowledge_launch_ticket_detail.contract.test.mjs passed\n');
