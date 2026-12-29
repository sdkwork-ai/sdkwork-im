#!/usr/bin/env node
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

function read(relativePath) {
  return fs.readFileSync(path.join(repoRoot, relativePath), 'utf8');
}

function readJson(relativePath) {
  return JSON.parse(read(relativePath));
}

const rootCargo = read('Cargo.toml');
assert.match(
  rootCargo,
  /sdkwork_database_config\s*=\s*\{[^}]*sdkwork-database-config/u,
  'Cargo.toml must declare sdkwork-database-config workspace dependency',
);
assert.match(
  rootCargo,
  /sdkwork_database_sqlx\s*=\s*\{[^}]*sdkwork-database-sqlx/u,
  'Cargo.toml must declare sdkwork-database-sqlx workspace dependency',
);

const postgresAdapters = [
  'adapters/postgres-journal/Cargo.toml',
  'adapters/postgres-realtime/Cargo.toml',
  'adapters/social-postgres/Cargo.toml',
];
for (const relativePath of postgresAdapters) {
  const cargo = read(relativePath);
  assert.match(
    cargo,
    /sdkwork_database_config\.workspace\s*=\s*true/u,
    `${relativePath} must consume sdkwork-database-config from workspace dependencies`,
  );
}

const databasePoolCargo = read('crates/sdkwork-im-database-pool/Cargo.toml');
assert.match(databasePoolCargo, /sdkwork_database_sqlx\.workspace\s*=\s*true/u);
assert.match(databasePoolCargo, /sdkwork_database_config\.workspace\s*=\s*true/u);

const databasePoolLib = read('crates/sdkwork-im-database-pool/src/lib.rs');
assert.match(databasePoolLib, /create_im_database_pool_from_env/u);
assert.match(databasePoolLib, /bootstrap_im_database_from_env/u);

const databaseHostCargo = read('crates/sdkwork-im-database-host/Cargo.toml');
assert.match(databaseHostCargo, /sdkwork_database_lifecycle/u);

const specsReadme = read('specs/README.md');
assert.match(specsReadme, /DATABASE_SPEC\.md/u);

const postgresBaselinePath = 'database/ddl/baseline/postgres/0001_im_baseline.sql';
assert.ok(
  fs.existsSync(path.join(repoRoot, postgresBaselinePath)),
  `${postgresBaselinePath} must exist for L2 lifecycle`,
);

const databaseManifest = readJson('database/database.manifest.json');
assert.deepEqual(
  databaseManifest.engines,
  ['postgres'],
  'IM runtime persistence engines must match the PostgreSQL-only database manifest',
);
assert.equal(
  databaseManifest.defaultEngine,
  'postgres',
  'IM runtime persistence must default to PostgreSQL',
);
assert.equal(
  databaseManifest.baselineStrategy,
  'baseline-plus-migrations',
  'IM lifecycle must keep the immutable baseline plus versioned migrations',
);

const rootPackage = readJson('package.json');
const materializeContractCommand = rootPackage.scripts?.['db:materialize:contract'] ?? '';
assert.equal(
  materializeContractCommand,
  'node tools/materialize_im_database_contract.mjs --write',
  'db:materialize:contract must compose the IM baseline and PostgreSQL migrations',
);
assert.equal(
  rootPackage.scripts?.['db:contract:check'],
  'node tools/materialize_im_database_contract.mjs',
  'db:contract:check must verify the composed database contract without writing it',
);

const materializer = read('tools/materialize_im_database_contract.mjs');
assert.match(materializer, /databaseRoot, 'migrations', 'postgres'/u);
assert.match(materializer, /\.up\.sql/u);
assert.match(materializer, /baseline-plus-migrations/u);
for (const retiredRegistry of [
  'specs/database-prefix-registry.json',
  'specs/database-table-registry.json',
]) {
  assert.equal(
    fs.existsSync(path.join(repoRoot, retiredRegistry)),
    false,
    `${retiredRegistry} must remain deleted; database/contract is the single authority`,
  );
}

const messageStore = read('adapters/postgres-journal/src/message_store.rs');
assert.match(
  messageStore,
  /insert into im_conversation_messages_detail/u,
  'message store insert must dual-write the payload detail row in the same statement',
);
const messagePostPersistence = read('adapters/postgres-journal/src/message_post_persistence.rs');
assert.match(
  messagePostPersistence,
  /insert into im_conversation_messages_detail/u,
  'message post/update persistence must dual-write the payload detail row',
);
assert.match(
  messagePostPersistence,
  /do update set payload_json = excluded\.payload_json/u,
  'edited message must upsert the payload detail row',
);
assert.match(
  messageStore,
  /inner join im_conversation_messages_detail as d/u,
  'single-record message reads must join the payload detail row',
);
assert.match(
  messageStore,
  /d\.payload_json::text/u,
  'single-record message reads must project payload from the detail row',
);
const cloudMessaging = read('services/im-cloud-service/src/messaging.rs');
assert.match(
  cloudMessaging,
  /INNER JOIN im_cloud_messages_detail AS d/u,
  'IM Cloud single-record message reads must join the payload detail row',
);
assert.match(
  cloudMessaging,
  /d\.payload_json AS payload_json/u,
  'IM Cloud single-record message reads must project payload from the detail row',
);
assert.match(
  cloudMessaging,
  /WHERE inserted\.tenant_id = \$1 AND inserted\.organization_id = \$2/u,
  'IM Cloud message insert must dual-write the payload detail row in one scoped CTE',
);
assert.match(
  cloudMessaging,
  /WHERE updated\.tenant_id = \$1 AND updated\.organization_id = \$2/u,
  'IM Cloud message edit must dual-write the payload detail row in one scoped CTE',
);
assert.match(
  cloudMessaging,
  /DO UPDATE SET payload_json = EXCLUDED\.payload_json/u,
  'IM Cloud message edit must upsert the payload detail row',
);
assert.match(
  cloudMessaging,
  /INSERT INTO im_cloud_user_events_detail/u,
  'IM Cloud per-user sync event append must dual-write the payload detail row',
);
assert.match(
  cloudMessaging,
  /WHERE inserted\.tenant_id = \$1 AND inserted\.organization_id = \$2/u,
  'IM Cloud per-user sync event dual-write must keep explicit tenant and organization scope',
);
const cloudUserEventBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  cloudUserEventBaseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_user_events_detail \([\s\S]*?FOREIGN KEY \([\s\S]*?REFERENCES im_cloud_user_events \([\s\S]*?ON DELETE CASCADE/u,
  'IM Cloud user event detail table must be a scoped 1:1 cascade child of im_cloud_user_events',
);
assert.match(
  cloudUserEventBaseline,
  /im_cloud_user_events_detail[\s\S]*?octet_length\(payload_json::text\) <= 1048576/u,
  'IM Cloud user event detail payload must keep the 1 MiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0023_im_cloud_user_event_detail.up.sql')
    .includes('FROM im_cloud_user_events AS event'),
  'IM Cloud user event detail migration must backfill existing event payloads',
);
assert.ok(
  read('database/migrations/postgres/0023_im_cloud_user_event_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_cloud_user_events_detail'),
  'IM Cloud user event detail rollback must drop only the detail side table',
);
const outboxStore = read('adapters/postgres-journal/src/outbox_store.rs');
assert.match(
  outboxStore,
  /with inserted as \(\s*insert into im_outbox_events[\s\S]*?insert into im_outbox_events_detail/u,
  'outbox enqueue SQL must dual-write the payload detail row in one statement',
);
assert.match(
  outboxStore,
  /where inserted\.tenant_id = \$1 and inserted\.organization_id = \$2/u,
  'outbox enqueue dual-write must keep explicit tenant and organization scope',
);
assert.match(
  outboxStore,
  /inner join im_outbox_events_detail as detail/u,
  'outbox claim and single-event reads must join the payload detail row',
);
assert.match(
  outboxStore,
  /detail\.payload_json::text/u,
  'outbox reads must project payload from the detail row',
);
assert.match(
  outboxStore,
  /for update of event skip locked/u,
  'outbox claim must lock only the parent event rows while joining detail',
);
const knowledgebaseRuntime = read(
  'services/sdkwork-comms-conversation-service/src/runtime/knowledgebase.rs',
);
assert.match(
  knowledgebaseRuntime,
  /insert into im_outbox_events_detail/u,
  'group knowledgebase outbox enqueue must dual-write the payload detail row',
);
assert.match(
  knowledgebaseRuntime,
  /where upserted\.tenant_id = \$1 and upserted\.organization_id = \$2/u,
  'group knowledgebase outbox dual-write must keep explicit tenant and organization scope',
);
const messagePostOutbox = read('adapters/postgres-journal/src/message_post_persistence.rs');
assert.match(
  messagePostOutbox,
  /from im_outbox_events as event\s+inner join im_outbox_events_detail as detail/u,
  'message post replay outbox reads must join the payload detail row',
);
assert.match(
  messagePostOutbox,
  /detail\.payload_json ->> 'messageId' = \$5/u,
  'message post replay outbox count must filter on the detail payload row',
);
assert.match(
  messagePostOutbox,
  /for update of event/u,
  'conversation outbox identity lookup must lock only the parent outbox row',
);
const outboxBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  outboxBaseline,
  /CREATE TABLE IF NOT EXISTS im_outbox_events_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, outbox_id\)\s*REFERENCES im_outbox_events \(tenant_id, organization_id, outbox_id\)\s*ON DELETE CASCADE/u,
  'outbox detail table must be a scoped 1:1 cascade child of im_outbox_events',
);
assert.match(
  outboxBaseline,
  /im_outbox_events_detail[\s\S]*?octet_length\(payload_json::text\) <= 1048576/u,
  'outbox detail payload must keep the 1 MiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0024_im_outbox_event_detail.up.sql')
    .includes('FROM im_outbox_events AS event'),
  'outbox detail migration must backfill existing outbox payloads',
);
assert.ok(
  read('database/migrations/postgres/0024_im_outbox_event_detail.up.sql')
    .includes('im_outbox_events_detail'),
  'outbox detail migration must create the detail table',
);
assert.ok(
  read('database/migrations/postgres/0024_im_outbox_event_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_outbox_events_detail'),
  'outbox detail rollback must drop only the detail side table',
);
const realtimeContracts = read('crates/im-postgres-realtime-contracts/src/lib.rs');
assert.match(
  realtimeContracts,
  /with inserted as \(\s*insert into im_realtime_device_events[\s\S]*?insert into im_realtime_device_events_detail/u,
  'realtime device event upsert must dual-write the payload detail row in one statement',
);
assert.match(
  realtimeContracts,
  /where inserted\.tenant_id = \$1 and inserted\.organization_id = \$2/u,
  'realtime device event dual-write must keep explicit tenant and organization scope',
);
const realtimeBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  realtimeBaseline,
  /CREATE TABLE IF NOT EXISTS im_realtime_device_events_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, client_route_scope_key, realtime_seq\)\s*REFERENCES im_realtime_device_events \([\s\S]*?\) ON DELETE CASCADE/u,
  'realtime device event detail table must be a scoped 1:1 cascade child of im_realtime_device_events',
);
assert.match(
  realtimeBaseline,
  /im_realtime_device_events_detail[\s\S]*?octet_length\(payload_json::text\) <= 1048576/u,
  'realtime device event detail payload must keep the 1 MiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0025_im_realtime_device_event_detail.up.sql')
    .includes('FROM im_realtime_device_events AS event'),
  'realtime device event detail migration must backfill existing event payloads',
);
assert.ok(
  read('database/migrations/postgres/0025_im_realtime_device_event_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_realtime_device_events_detail'),
  'realtime device event detail rollback must drop only the detail side table',
);
const streamStateStore = read('adapters/postgres-journal/src/stream_state_store.rs');
assert.match(
  streamStateStore,
  /insert into im_stream_frames_detail/u,
  'stream frame append must dual-write the payload detail row in the same statement',
);
assert.match(
  streamStateStore,
  /where inserted\.tenant_id = \$1 and inserted\.organization_id = \$2/u,
  'stream frame dual-write must keep explicit tenant and organization scope',
);
assert.match(
  streamStateStore,
  /inner join im_stream_frames_detail as detail/u,
  'single-record stream frame reads must join the payload detail row',
);
assert.match(
  streamStateStore,
  /detail\.payload_json::text/u,
  'single-record stream frame reads must project payload from the detail row',
);
assert.match(
  streamStateStore,
  /with inserted as \(\s*insert into im_stream_sessions[\s\S]*?insert into im_stream_sessions_detail/u,
  'stream session create must dual-write the payload detail row in one statement',
);
assert.match(
  streamStateStore,
  /with updated as \(\s*update im_stream_sessions[\s\S]*?insert into im_stream_sessions_detail/u,
  'stream session update must dual-write the payload detail row in one statement',
);
assert.match(
  streamStateStore,
  /where updated\.tenant_id = \$1 and updated\.organization_id = \$2/u,
  'stream session update dual-write must keep explicit tenant and organization scope',
);
assert.match(
  streamStateStore,
  /inner join im_stream_sessions_detail as detail/u,
  'stream session single-record reads must join the payload detail row',
);
assert.match(
  streamStateStore,
  /for update of session/u,
  'stream session lock read must lock only the parent session row while joining detail',
);
const streamBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  streamBaseline,
  /CREATE TABLE IF NOT EXISTS im_stream_frames_detail \([\s\S]*?PRIMARY KEY \(tenant_id, organization_id, stream_id, frame_seq\)[\s\S]*?REFERENCES im_stream_frames \(tenant_id, organization_id, stream_id, frame_seq\)\s*ON DELETE CASCADE/u,
  'stream frame detail table must be a scoped 1:1 cascade child of im_stream_frames',
);
assert.match(
  streamBaseline,
  /im_stream_frames_detail[\s\S]*?octet_length\(payload_json::text\) <= 1048576/u,
  'stream frame detail payload must keep the 1 MiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0022_im_stream_frame_detail.up.sql')
    .includes('FROM im_stream_frames AS frame'),
  'stream frame detail migration must backfill existing frame payloads',
);
assert.ok(
  read('database/migrations/postgres/0022_im_stream_frame_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_stream_frames_detail'),
  'stream frame detail rollback must drop only the detail side table',
);

const automationStore = read('adapters/postgres-journal/src/automation_execution_store.rs');
assert.match(
  automationStore,
  /with upserted as \(\s*insert into im_automation_executions[\s\S]*?insert into im_automation_executions_detail/u,
  'automation execution upsert must dual-write the payload detail row in one statement',
);
assert.match(
  automationStore,
  /where upserted\.tenant_id = \$1 and upserted\.organization_id = \$2/u,
  'automation execution dual-write must keep explicit tenant and organization scope',
);
assert.match(
  automationStore,
  /on conflict \(tenant_id, organization_id, principal_kind, principal_id, execution_id\)\s*do update set\s*input_payload_json = excluded\.input_payload_json/u,
  'automation execution detail upsert must keep payloads current on replay',
);
assert.match(
  automationStore,
  /inner join im_automation_executions_detail as detail/u,
  'automation execution single-record reads must join the payload detail row',
);
assert.match(
  automationStore,
  /detail\.input_payload_json::text,\s*detail\.output_payload_json::text/u,
  'automation execution reads must project payloads from the detail row',
);
const automationBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  automationBaseline,
  /CREATE TABLE IF NOT EXISTS im_automation_executions_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, principal_kind, principal_id, execution_id\)\s*REFERENCES im_automation_executions \([\s\S]*?\) ON DELETE CASCADE/u,
  'automation execution detail table must be a scoped 1:1 cascade child of im_automation_executions',
);
assert.match(
  automationBaseline,
  /im_automation_executions_detail[\s\S]*?octet_length\(input_payload_json::text\) <= 131072[\s\S]*?octet_length\(output_payload_json::text\) <= 1048576[\s\S]*?octet_length\(payload_json::text\) <= 1048576/u,
  'automation execution detail payloads must keep their database byte budgets',
);
assert.ok(
  read('database/migrations/postgres/0026_im_automation_execution_detail.up.sql')
    .includes('FROM im_automation_executions AS execution'),
  'automation execution detail migration must backfill existing payloads',
);
assert.ok(
  read('database/migrations/postgres/0026_im_automation_execution_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_automation_executions_detail'),
  'automation execution detail rollback must drop only the detail side table',
);

const notificationStore = read('adapters/postgres-journal/src/notification_task_store.rs');
assert.match(
  notificationStore,
  /with upserted as \(\s*insert into im_notification_tasks[\s\S]*?insert into im_notification_tasks_detail/u,
  'notification task upsert must dual-write the payload detail row in one statement',
);
assert.match(
  notificationStore,
  /with inserted as \(\s*insert into im_notification_tasks[\s\S]*?insert into im_notification_tasks_detail/u,
  'notification task enqueue must dual-write the payload detail row in one statement',
);
assert.match(
  notificationStore,
  /where inserted\.tenant_id = \$1 and inserted\.organization_id = \$2/u,
  'notification task enqueue dual-write must keep explicit tenant and organization scope',
);
assert.match(
  notificationStore,
  /inner join im_notification_tasks_detail as detail/u,
  'notification task single-record and claim reads must join the payload detail row',
);
assert.match(
  notificationStore,
  /for update of task skip locked/u,
  'notification task claim must lock only parent task rows while joining detail',
);
const notificationBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  notificationBaseline,
  /CREATE TABLE IF NOT EXISTS im_notification_tasks_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, notification_id\)\s*REFERENCES im_notification_tasks \(tenant_id, organization_id, notification_id\)\s*ON DELETE CASCADE/u,
  'notification task detail table must be a scoped 1:1 cascade child of im_notification_tasks',
);
assert.match(
  notificationBaseline,
  /im_notification_tasks_detail[\s\S]*?octet_length\(payload_json::text\) <= 262144/u,
  'notification task detail payload must keep the 256 KiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0027_im_notification_task_detail.up.sql')
    .includes('FROM im_notification_tasks AS task'),
  'notification task detail migration must backfill existing payloads',
);
assert.ok(
  read('database/migrations/postgres/0027_im_notification_task_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_notification_tasks_detail'),
  'notification task detail rollback must drop only the detail side table',
);

const journalQueries = read('adapters/postgres-journal/src/journal_queries.rs');
assert.match(
  journalQueries,
  /with inserted as \(\s*insert into im_commit_journal[\s\S]*?insert into im_commit_journal_detail/u,
  'commit journal append must dual-write the payload detail row in one statement',
);
assert.match(
  journalQueries,
  /where inserted\.tenant_id = \$4 and inserted\.organization_id = \$5/u,
  'commit journal append dual-write must keep explicit tenant and organization scope',
);
const journalBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  journalBaseline,
  /CREATE TABLE IF NOT EXISTS im_commit_journal_detail \([\s\S]*?FOREIGN KEY \(partition_key, commit_offset\)\s*REFERENCES im_commit_journal \(partition_key, commit_offset\)\s*ON DELETE CASCADE/u,
  'commit journal detail table must be a cascade child of im_commit_journal',
);
assert.match(
  journalBaseline,
  /im_commit_journal_detail[\s\S]*?octet_length\(payload_json::text\) <= 1048576/u,
  'commit journal detail payload must keep the 1 MiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0028_im_commit_journal_detail.up.sql')
    .includes('FROM im_commit_journal AS journal'),
  'commit journal detail migration must backfill existing journal payloads',
);
assert.ok(
  read('database/migrations/postgres/0028_im_commit_journal_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_commit_journal_detail'),
  'commit journal detail rollback must drop only the detail side table',
);

const rtcStateStore = read('adapters/postgres-rtc-state/src/lib.rs');
assert.match(
  rtcStateStore,
  /WITH upserted AS \(\s*INSERT INTO im_rtc_sessions[\s\S]*?INSERT INTO im_rtc_sessions_detail/u,
  'RTC session save must dual-write the payload detail row in one statement',
);
assert.match(
  rtcStateStore,
  /WHERE upserted\.tenant_id = \$1 AND upserted\.organization_id = \$32/u,
  'RTC session dual-write must keep explicit tenant and organization scope',
);
assert.match(
  rtcStateStore,
  /INNER JOIN im_rtc_sessions_detail AS detail/u,
  'RTC session single-record reads must join the payload detail row',
);
assert.match(
  rtcStateStore,
  /FOR UPDATE OF session/u,
  'RTC session epoch read must lock only the parent session row while joining detail',
);
const rtcBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  rtcBaseline,
  /CREATE TABLE IF NOT EXISTS im_rtc_sessions_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, rtc_session_id\)\s*REFERENCES im_rtc_sessions \(tenant_id, organization_id, rtc_session_id\)\s*ON DELETE CASCADE/u,
  'RTC session detail table must be a scoped 1:1 cascade child of im_rtc_sessions',
);
assert.match(
  rtcBaseline,
  /im_rtc_sessions_detail[\s\S]*?octet_length\(payload_json::text\) <= 262144/u,
  'RTC session detail payload must keep the 256 KiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0029_im_rtc_session_detail.up.sql')
    .includes('FROM im_rtc_sessions AS session'),
  'RTC session detail migration must backfill existing payloads',
);
assert.ok(
  read('database/migrations/postgres/0029_im_rtc_session_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_rtc_sessions_detail'),
  'RTC session detail rollback must drop only the detail side table',
);

const auditService = read('services/audit-service/src/lib.rs');
assert.match(
  auditService,
  /with inserted as \(\s*insert into im_audit_records[\s\S]*?insert into im_audit_records_detail/u,
  'audit record insert must dual-write the payload detail row in one statement',
);
assert.match(
  auditService,
  /where inserted\.tenant_id = \$1 and inserted\.organization_id = \$2/u,
  'audit record dual-write must keep explicit tenant and organization scope',
);
assert.match(
  auditService,
  /inner join im_audit_records_detail as detail/u,
  'audit idempotency read must join the payload detail row',
);
const auditBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  auditBaseline,
  /CREATE TABLE IF NOT EXISTS im_audit_records_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, audit_seq\)\s*REFERENCES im_audit_records \(tenant_id, organization_id, audit_seq\)\s*ON DELETE CASCADE/u,
  'audit record detail table must be a scoped 1:1 cascade child of im_audit_records',
);
assert.match(
  auditBaseline,
  /im_audit_records_detail[\s\S]*?payload IS NULL OR octet_length\(payload\) <= 131072/u,
  'audit record detail payload must keep the 128 KiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0030_im_audit_record_detail.up.sql')
    .includes('FROM im_audit_records AS record'),
  'audit record detail migration must backfill existing payloads',
);
assert.ok(
  read('database/migrations/postgres/0030_im_audit_record_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_audit_records_detail'),
  'audit record detail rollback must drop only the detail side table',
);
const streamSessionBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  streamSessionBaseline,
  /CREATE TABLE IF NOT EXISTS im_stream_sessions_detail \([\s\S]*?PRIMARY KEY \(tenant_id, organization_id, stream_id\)[\s\S]*?REFERENCES im_stream_sessions \(tenant_id, organization_id, stream_id\)\s*ON DELETE CASCADE/u,
  'stream session detail table must be a scoped 1:1 cascade child of im_stream_sessions',
);
assert.match(
  streamSessionBaseline,
  /im_stream_sessions_detail[\s\S]*?octet_length\(payload_json::text\) <= 65536/u,
  'stream session detail payload must keep the 64 KiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0032_im_stream_session_detail.up.sql')
    .includes('FROM im_stream_sessions AS session'),
  'stream session detail migration must backfill existing session payloads',
);
assert.ok(
  read('database/migrations/postgres/0032_im_stream_session_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_stream_sessions_detail'),
  'stream session detail rollback must drop only the detail side table',
);
const aggregateStore = read('adapters/postgres-journal/src/aggregate_store.rs');
assert.match(
  aggregateStore,
  /with upserted as \(\s*insert into im_conversation_members[\s\S]*?insert into im_conversation_members_detail/u,
  'conversation member upsert must dual-write the attributes detail row in one statement',
);
assert.match(
  aggregateStore,
  /where upserted\.tenant_id = \$1 and upserted\.organization_id = \$2/u,
  'conversation member dual-write must keep explicit tenant and organization scope',
);
assert.match(
  aggregateStore,
  /inner join im_conversation_members_detail as detail/u,
  'single-record conversation member reads must join the attributes detail row',
);
const messagePostMember = read('adapters/postgres-journal/src/message_post_persistence.rs');
assert.match(
  messagePostMember,
  /with upserted as \(\s*insert into im_conversation_members[\s\S]*?insert into im_conversation_members_detail/u,
  'normalized conversation member upsert must dual-write the attributes detail row',
);
assert.match(
  messagePostMember,
  /on conflict \(tenant_id, organization_id, conversation_id, principal_kind, principal_id\)\s*do update set\s*attributes_json = excluded\.attributes_json/u,
  'normalized conversation member detail upsert must keep attributes current',
);
const memberBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  memberBaseline,
  /CREATE TABLE IF NOT EXISTS im_conversation_members_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, conversation_id, principal_kind, principal_id\)\s*REFERENCES im_conversation_members \([\s\S]*?\) ON DELETE CASCADE/u,
  'conversation member detail table must be a scoped 1:1 cascade child of im_conversation_members',
);
assert.match(
  memberBaseline,
  /im_conversation_members_detail[\s\S]*?octet_length\(attributes_json::text\) <= 65536/u,
  'conversation member detail attributes must keep the 64 KiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0033_im_conversation_member_detail.up.sql')
    .includes('FROM im_conversation_members AS member'),
  'conversation member detail migration must backfill existing attributes',
);
assert.ok(
  read('database/migrations/postgres/0033_im_conversation_member_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_conversation_members_detail'),
  'conversation member detail rollback must drop only the detail side table',
);
const cloudApplication = read('services/im-cloud-service/src/application.rs');
assert.match(
  cloudApplication,
  /WITH inserted AS \([\s\S]*?INSERT INTO im_cloud_applications_detail/u,
  'IM Cloud application create must dual-write the settings detail row in one statement',
);
assert.match(
  cloudApplication,
  /WHERE inserted\.tenant_id = \$1 AND inserted\.organization_id = \$2/u,
  'IM Cloud application create dual-write must keep explicit tenant and organization scope',
);
assert.match(
  cloudApplication,
  /WITH updated AS \([\s\S]*?INSERT INTO im_cloud_applications_detail/u,
  'IM Cloud application update must dual-write the settings detail row in one statement',
);
assert.match(
  cloudApplication,
  /ON CONFLICT \(tenant_id, organization_id, application_id\) DO UPDATE SET[\s\\]*settings_json = EXCLUDED\.settings_json/u,
  'IM Cloud application detail update must keep settings current',
);
assert.match(
  cloudApplication,
  /INNER JOIN im_cloud_applications_detail AS detail/u,
  'IM Cloud application settings reads must join the detail row',
);
const cloudApplicationBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  cloudApplicationBaseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_applications_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, application_id\)\s*REFERENCES im_cloud_applications \(tenant_id, organization_id, application_id\)\s*ON DELETE CASCADE/u,
  'IM Cloud application detail table must be a scoped 1:1 cascade child of im_cloud_applications',
);
assert.match(
  cloudApplicationBaseline,
  /im_cloud_applications_detail[\s\S]*?octet_length\(settings_json::text\) <= 65536/u,
  'IM Cloud application detail settings must keep the 64 KiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0034_im_cloud_application_detail.up.sql')
    .includes('FROM im_cloud_applications AS application'),
  'IM Cloud application detail migration must backfill existing settings',
);
assert.ok(
  read('database/migrations/postgres/0034_im_cloud_application_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_cloud_applications_detail'),
  'IM Cloud application detail rollback must drop only the detail side table',
);
const realtimeStateAdapter = read('adapters/postgres-realtime/src/lib.rs');
assert.match(
  realtimeStateAdapter,
  /with upserted as \(\s*insert into im_presence_states[\s\S]*?insert into im_presence_states_detail/u,
  'presence state upsert must dual-write the payload detail row in one statement',
);
assert.match(
  realtimeStateAdapter,
  /with updated as \(\s*update im_presence_states[\s\S]*?insert into im_presence_states_detail/u,
  'presence state expiry update must dual-write the payload detail row in one statement',
);
assert.match(
  realtimeStateAdapter,
  /where upserted\.tenant_id = \$1 and upserted\.organization_id = \$2/u,
  'presence state dual-write must keep explicit tenant and organization scope',
);
assert.match(
  realtimeStateAdapter,
  /inner join im_presence_states_detail as detail/u,
  'presence single-record read must join the payload detail row',
);
const presenceBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  presenceBaseline,
  /CREATE TABLE IF NOT EXISTS im_presence_states_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, principal_kind, principal_id, device_id\)\s*REFERENCES im_presence_states \([\s\S]*?\) ON DELETE CASCADE/u,
  'presence state detail table must be a scoped 1:1 cascade child of im_presence_states',
);
assert.match(
  presenceBaseline,
  /im_presence_states_detail[\s\S]*?octet_length\(payload_json::text\) <= 16384/u,
  'presence state detail payload must keep the 16 KiB database budget',
);
assert.ok(
  read('database/migrations/postgres/0036_im_presence_state_detail.up.sql')
    .includes('FROM im_presence_states AS state'),
  'presence state detail migration must backfill existing payloads',
);
assert.ok(
  read('database/migrations/postgres/0036_im_presence_state_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_presence_states_detail'),
  'presence state detail rollback must drop only the detail side table',
);
const cloudIdentity = read('services/im-cloud-service/src/identity.rs');
assert.match(
  cloudIdentity,
  /WITH inserted AS \([\s\S]*?INSERT INTO im_cloud_users_detail/u,
  'IM Cloud user create must dual-write the payload detail row in one statement',
);
assert.match(
  cloudIdentity,
  /WHERE inserted\.tenant_id = \$1 AND inserted\.organization_id = \$2/u,
  'IM Cloud user create dual-write must keep explicit tenant and organization scope',
);
assert.match(
  cloudIdentity,
  /WITH updated AS \([\s\S]*?INSERT INTO im_cloud_users_detail/u,
  'IM Cloud user update must dual-write the payload detail row in one statement',
);
assert.match(
  cloudIdentity,
  /ON CONFLICT \(tenant_id, organization_id, application_id, environment, user_id\)[\s\S]*?profile_json = EXCLUDED\.profile_json/u,
  'IM Cloud user detail update must keep profile payloads current',
);
assert.match(
  cloudIdentity,
  /INNER JOIN im_cloud_users_detail AS detail/u,
  'IM Cloud single-user reads must join the payload detail row',
);
const cloudUserBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  cloudUserBaseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_users_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, application_id, environment, user_id\)\s*REFERENCES im_cloud_users \(tenant_id, organization_id, application_id, environment, user_id\)\s*ON DELETE CASCADE/u,
  'IM Cloud user detail table must be a scoped 1:1 cascade child of im_cloud_users',
);
assert.match(
  cloudUserBaseline,
  /im_cloud_users_detail[\s\S]*?octet_length\(profile_json::text\) <= 65536[\s\S]*?octet_length\(custom_fields_json::text\) <= 65536[\s\S]*?octet_length\(tags_json::text\) <= 16384/u,
  'IM Cloud user detail payloads must keep their database budgets',
);
assert.ok(
  read('database/migrations/postgres/0037_im_cloud_user_detail.up.sql')
    .includes('FROM im_cloud_users AS user_row'),
  'IM Cloud user detail migration must backfill existing payloads',
);
assert.ok(
  read('database/migrations/postgres/0037_im_cloud_user_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_cloud_users_detail'),
  'IM Cloud user detail rollback must drop only the detail side table',
);
const credentialBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  credentialBaseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_credentials_detail \([\s\S]*?FOREIGN KEY \(tenant_id, organization_id, application_id, environment, credential_id\)\s*REFERENCES im_cloud_credentials \([\s\S]*?\) ON DELETE CASCADE/u,
  'IM Cloud credential detail table must be a scoped 1:1 cascade child of im_cloud_credentials',
);
assert.match(
  credentialBaseline,
  /im_cloud_credentials_detail[\s\S]*?octet_length\(scopes_json::text\) <= 16384/u,
  'IM Cloud credential detail scopes must keep the 16 KiB database budget',
);
assert.match(
  cloudApplication,
  /WITH inserted AS \([\s\S]*?INSERT INTO im_cloud_credentials_detail/u,
  'IM Cloud credential create must dual-write the scopes detail row in one statement',
);
assert.match(
  cloudApplication,
  /INNER JOIN im_cloud_credentials_detail AS detail/u,
  'IM Cloud credential reads must join the scopes detail row',
);
assert.ok(
  read('database/migrations/postgres/0039_im_cloud_credential_detail.up.sql')
    .includes('FROM im_cloud_credentials AS credential'),
  'IM Cloud credential detail migration must backfill existing scopes',
);
assert.ok(
  read('database/migrations/postgres/0039_im_cloud_credential_detail.down.sql')
    .includes('DROP TABLE IF EXISTS im_cloud_credentials_detail'),
  'IM Cloud credential detail rollback must drop only the detail side table',
);
const payloadBoundsBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
for (const constraint of [
  'chk_im_automation_executions_output_payload_size',
  'chk_im_automation_executions_payload_size',
  'chk_im_spaces_settings_size',
  'chk_im_chat_groups_settings_size',
  'chk_im_chat_channels_settings_size',
  'chk_im_user_profiles_notification_prefs_size',
  'chk_im_user_profiles_mute_settings_size',
  'chk_im_user_profiles_privacy_settings_size',
  'chk_im_user_settings_value_size',
]) {
  assert.ok(
    new RegExp(`CONSTRAINT\\s+${constraint}\\s+CHECK`, 'iu').test(payloadBoundsBaseline),
    `baseline must define ${constraint}`,
  );
}
const payloadBoundsUp = read('database/migrations/postgres/0038_im_jsonb_payload_bounds.up.sql');
assert.match(payloadBoundsUp, /ADD CONSTRAINT %I CHECK \(%s\) NOT VALID/u);
assert.match(payloadBoundsUp, /VALIDATE CONSTRAINT %I/u);
const payloadBoundsDown = read('database/migrations/postgres/0038_im_jsonb_payload_bounds.down.sql');
assert.match(payloadBoundsDown, /DROP CONSTRAINT IF EXISTS chk_im_user_settings_value_size/u);
assert.ok(
  !payloadBoundsBaseline.includes('idx_im_realtime_subscriptions_items_gin'),
  'realtime subscriptions payload must not carry a blanket GIN index',
);
assert.ok(
  read('database/migrations/postgres/0044_im_drop_unused_realtime_subscription_gin_index.up.sql')
    .includes('DROP INDEX CONCURRENTLY IF EXISTS idx_im_realtime_subscriptions_items_gin'),
  'realtime subscription GIN index removal must run concurrently',
);
const cloudUsageAuditDetailBaseline = read('database/ddl/baseline/postgres/0001_im_baseline.sql');
assert.match(
  cloudUsageAuditDetailBaseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_usage_records_detail \([\s\S]*?REFERENCES im_cloud_usage_records \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(metadata_json::text\) <= 65536/u,
  'IM Cloud usage metadata detail table must cascade from its hot fact row with the metadata budget',
);
assert.match(
  cloudUsageAuditDetailBaseline,
  /CREATE TABLE IF NOT EXISTS im_cloud_audit_records_detail \([\s\S]*?REFERENCES im_cloud_audit_records \([\s\S]*?\) ON DELETE CASCADE[\s\S]*?octet_length\(metadata_json::text\) <= 65536/u,
  'IM Cloud audit metadata detail table must cascade from its hot audit row with the metadata budget',
);
assert.match(
  read('services/im-cloud-service/src/metering.rs'),
  /WITH inserted AS \([\s\S]*?INSERT INTO im_cloud_usage_records_detail/u,
  'usage recording must dual-write the metadata detail row in one statement',
);
assert.match(
  cloudApplication,
  /WITH inserted AS \([\s\S]*?INSERT INTO im_cloud_audit_records_detail/u,
  'audit recording must dual-write the metadata detail row in one statement',
);
for (const [version, table] of [
  ['0045_im_cloud_usage_detail', 'im_cloud_usage_records_detail'],
  ['0046_im_cloud_audit_detail', 'im_cloud_audit_records_detail'],
]) {
  assert.ok(
    read(`database/migrations/postgres/${version}.up.sql`).includes(`CREATE TABLE IF NOT EXISTS ${table}`),
    `${version} must create ${table}`,
  );
  assert.ok(
    read(`database/migrations/postgres/${version}.down.sql`).includes(`DROP TABLE IF EXISTS ${table}`),
    `${version} rollback must drop only ${table}`,
  );
}
assert.ok(
  !cloudUsageAuditDetailBaseline.includes('idx_im_cloud_usage_records_metric'),
  'IM Cloud usage facts must not keep the metric-first historical scan index',
);
assert.match(
  cloudUsageAuditDetailBaseline,
  /CREATE INDEX IF NOT EXISTS idx_im_cloud_usage_records_summary\s+ON im_cloud_usage_records\s+\(tenant_id, organization_id, application_id, environment, period, metric\)\s+INCLUDE \(quantity\);/u,
  'IM Cloud usage facts must define the period-first covering summary index',
);
assert.ok(
  read('database/migrations/postgres/0047_im_cloud_usage_summary_index.up.sql')
    .includes('CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_im_cloud_usage_records_summary'),
  'IM Cloud usage summary index migration must build concurrently',
);

process.stdout.write('sdkwork-im database framework standard contract passed\n');
