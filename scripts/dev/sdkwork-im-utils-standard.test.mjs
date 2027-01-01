#!/usr/bin/env node
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

function read(relativePath) {
  return fs.readFileSync(path.join(repoRoot, relativePath), 'utf8');
}

// A module root such as `src/lib.rs` only re-exports its sibling modules, so the
// sdkwork-utils consumption is asserted over the crate's whole source tree.
function crateSources(relativePath) {
  const absolute = path.join(repoRoot, relativePath);
  if (!relativePath.endsWith('/lib.rs')) return [read(relativePath)];
  const sources = [];
  const walk = (directory) => {
    for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
      const target = path.join(directory, entry.name);
      if (entry.isDirectory()) walk(target);
      else if (entry.name.endsWith('.rs')) sources.push(fs.readFileSync(target, 'utf8'));
    }
  };
  walk(path.dirname(absolute));
  return sources;
}

const rootCargo = read('Cargo.toml');
assert.match(
  rootCargo,
  /sdkwork_utils_rust\s*=\s*\{[^}]*sdkwork-utils/u,
  'Cargo.toml must declare sdkwork_utils_rust workspace dependency for sdkwork-utils integration',
);

const workflow = JSON.parse(read('agent.workflow.json'));
const dependencyIds = new Set((workflow.dependencies || []).map((dependency) => dependency.id));
assert(
  dependencyIds.has('sdkwork-utils'),
  'agent.workflow.json must declare sdkwork-utils sibling checkout',
);

const pnpmWorkspace = read('pnpm-workspace.yaml');
assert.match(
  pnpmWorkspace,
  /sdkwork-utils\/packages\/sdkwork-utils-typescript/u,
  'pnpm-workspace.yaml must include sdkwork-utils-typescript sibling package',
);

const pcCorePackage = JSON.parse(
  read('apps/sdkwork-im-pc/packages/sdkwork-im-pc-core/package.json'),
);
assert(
  pcCorePackage.dependencies?.['@sdkwork/utils'],
  '@sdkwork/im-pc-core must depend on @sdkwork/utils for shared utility standardization',
);

const h5CorePackage = JSON.parse(
  read('apps/sdkwork-im-h5/packages/sdkwork-im-h5-core/package.json'),
);
assert(
  h5CorePackage.dependencies?.['@sdkwork/utils'],
  '@sdkwork/im-h5-core must depend on @sdkwork/utils for shared utility standardization',
);

const pcViteConfig = read('apps/sdkwork-im-pc/vite.config.ts');
assert.doesNotMatch(
  pcViteConfig,
  /sdkworkUtilsSourceRoot|sdkworkUtilsEntry/u,
  'apps/sdkwork-im-pc/vite.config.ts must not keep @sdkwork/utils src path aliases; resolve via package exports',
);
assert.doesNotMatch(
  pcViteConfig,
  /find:\s*\/\^@sdkwork\\\/utils/u,
  'apps/sdkwork-im-pc/vite.config.ts must not alias @sdkwork/utils to TypeScript source',
);

for (const relativePath of [
  'services/sdkwork-comms-conversation-service/src/runtime.rs',
  'adapters/postgres-realtime/src/lib.rs',
  'adapters/postgres-journal/src/lib.rs',
  'crates/im-app-context/src/lib.rs',
  'services/audit-service/src/lib.rs',
  'services/social-service/src/runtime.rs',
  'services/social-service/src/postgres/direct_chat.rs',
  'services/social-service/src/friendship.rs',
]) {
  const consumesUtils = crateSources(relativePath).some((source) => /sdkwork_utils_rust/u.test(source));
  assert(
    consumesUtils,
    `${relativePath} must consume sdkwork-utils-rust instead of local crypto helpers`,
  );
}

for (const relativePath of [
  'services/sdkwork-comms-conversation-service/src/runtime.rs',
  'adapters/postgres-realtime/src/lib.rs',
  'adapters/postgres-journal/src/lib.rs',
  'crates/im-app-context/src/lib.rs',
  'services/audit-service/src/lib.rs',
  'services/social-service/src/runtime.rs',
  'services/social-service/src/postgres/direct_chat.rs',
  'services/social-service/src/friendship.rs',
  'services/session-gateway/src/cluster_route_event_auth.rs',
]) {
  const source = read(relativePath);
  assert.doesNotMatch(
    source,
    /use sha2::/u,
    `${relativePath} must not import sha2 directly when sdkwork-utils provides crypto helpers`,
  );
}

for (const relativePath of [
  'services/social-service/src/friendship.rs',
  'crates/im-app-context/src/lib.rs',
]) {
  const source = read(relativePath);
  assert.doesNotMatch(
    source,
    /use base64::/u,
    `${relativePath} must use sdkwork_utils_rust base64url helpers instead of direct base64 imports`,
  );
}

const packageWorkflow = read('.github/workflows/package.yml');
assert.match(
  packageWorkflow,
  /vars\.SDKWORK_UTILS_REF/u,
  'package workflow must resolve sdkwork_utils_ref from the repository variable when dispatch inputs are over budget',
);
assert.match(
  packageWorkflow,
  /SDKWORK_UTILS_REF/u,
  'package workflow dependency_refs_json must include SDKWORK_UTILS_REF',
);

process.stdout.write('sdkwork-im utils standard passed\n');
