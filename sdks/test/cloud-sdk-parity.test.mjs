#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const LANGUAGES = [
  'csharp',
  'flutter',
  'go',
  'java',
  'kotlin',
  'python',
  'rust',
  'swift',
  'typescript',
];
const SKIP_DIRS = new Set([
  '.sdkwork',
  '.dart_tool',
  'build',
  'dist',
  'node_modules',
  'manual-backups',
  'target',
]);

function* walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) {
      if (!SKIP_DIRS.has(entry.name)) {
        yield* walk(path.join(dir, entry.name));
      }
      continue;
    }
    if (entry.isFile()) {
      yield path.join(dir, entry.name);
    }
  }
}

function hasCloudSurface(workspace) {
  const generatedRoot = path.join(workspace, 'generated', 'server-openapi');
  if (!statSync(generatedRoot, { throwIfNoEntry: false })?.isDirectory()) {
    return { generated: false, cloudFile: false, cloudOperation: false };
  }
  let cloudFile = false;
  let cloudOperation = false;
  let serverKeyAuth = false;
  let dualTokenAuth = false;
  const requiredModels = [
    'CloudUser',
    'CloudToken',
    'CloudSyncEvent',
    'CloudConversation',
    'CloudMessage',
    'CloudConversationPreferences',
  ];
  const requiredPaths = [
    '/cloud/users',
    '/cloud/conversations',
    '/cloud/usage',
    '/cloud/client/me',
    '/cloud/client/sync',
    '/cloud/client/conversations',
  ];
  let combined = '';
  for (const file of walk(generatedRoot)) {
    const base = path.basename(file);
    if (/cloud/iu.test(base)) {
      cloudFile = true;
    }
    if (!/\.(ts|go|py|java|kt|cs|swift|rs|dart)$/u.test(file)) {
      continue;
    }
    const text = readFileSync(file, 'utf8');
    combined += `${text}\n`;
    if (!serverKeyAuth && /x-api-key/iu.test(text)) {
      serverKeyAuth = true;
    }
    if (!dualTokenAuth && /access-token/iu.test(text)) {
      dualTokenAuth = true;
    }
    if (
      !cloudOperation
      && (
        /\/cloud\/client/iu.test(text)
        || /cloudClient/iu.test(text)
        || /cloud_client/iu.test(text)
      )
    ) {
      cloudOperation = true;
    }
  }
  return {
    generated: true,
    cloudFile,
    cloudOperation,
    serverKeyAuth,
    dualTokenAuth,
    missingModels: requiredModels.filter((model) => !combined.includes(model)),
    missingPaths: requiredPaths.filter((pathFragment) => !combined.includes(pathFragment)),
  };
}

for (const language of LANGUAGES) {
  const workspace = path.join(ROOT, 'sdkwork-im-sdk', `sdkwork-im-sdk-${language}`);
  const surface = hasCloudSurface(workspace);
  assert.equal(
    surface.generated,
    true,
    `${language} generated transport workspace must exist`,
  );
  assert.equal(
    surface.cloudFile,
    true,
    `${language} generated transport must include cloud API/model files`,
  );
  assert.equal(
    surface.cloudOperation,
    true,
    `${language} generated transport must include cloud client/server operations`,
  );
  assert.equal(
    surface.serverKeyAuth,
    true,
    `${language} generated HTTP client must support X-API-Key server authentication`,
  );
  assert.equal(
    surface.dualTokenAuth,
    true,
    `${language} generated HTTP client must support dual-token/Access-Token authentication`,
  );
  assert.deepEqual(
    surface.missingModels,
    [],
    `${language} generated transport must include cloud identity, sync, conversation, and message models`,
  );
  assert.deepEqual(
    surface.missingPaths,
    [],
    `${language} generated transport must expose cloud server and client operations`,
  );
}

const openapi = readFileSync(
  path.join(ROOT, 'sdkwork-im-sdk', 'openapi', 'sdkwork-im-im.openapi.yaml'),
  'utf8',
);
for (const operationId of [
  'cloudUsers.create',
  'cloudUsers.update',
  'cloudUsers.tokens.create',
  'cloudClient.me.retrieve',
  'cloudClient.sync.list',
  'cloudClient.messages.create',
]) {
  assert.ok(
    openapi.includes(`operationId: ${operationId}`),
    `IM SDK authority OpenAPI must define ${operationId}`,
  );
}

process.stdout.write(
  `IM Cloud SDK language parity passed for ${LANGUAGES.length} languages\n`,
);
