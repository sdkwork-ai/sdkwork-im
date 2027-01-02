import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, it } from 'node:test';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, '..', '..');
const APPS_ROOT = path.join(REPO_ROOT, 'apps');
const ARCHITECTURES = new Set([
  'pc', 'pad', 'h5', 'static-web', 'flutter-mobile', 'mini-program',
  'android-mobile', 'ios-mobile', 'harmony-mobile', 'uniapp', 'uniappx',
  'unity', 'desktop', 'server', 'api',
]);

function collectManifests(dir, out = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === 'node_modules' || entry.name === 'dist' || entry.name === 'build') continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) collectManifests(full, out);
    else if (entry.name === 'demo.manifest.json') out.push(full);
  }
  return out;
}

describe('IM application demo packages', () => {
  const appRoots = fs.readdirSync(APPS_ROOT, { withFileTypes: true })
    .filter((entry) => entry.isDirectory() && !entry.name.startsWith('__'))
    .map((entry) => path.join(APPS_ROOT, entry.name));

  it('every active application root ships at least one valid demo manifest', () => {
    for (const appRoot of appRoots) {
      const manifests = collectManifests(appRoot);
      assert.ok(manifests.length > 0, `${path.relative(REPO_ROOT, appRoot)} must ship a demo package`);
      for (const manifestPath of manifests) {
        const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
        assert.equal(manifest.schemaVersion, 1);
        assert.equal(manifest.kind, 'sdkwork.app.demo');
        assert.ok(ARCHITECTURES.has(manifest.architecture));
        const appManifestPath = path.join(appRoot, 'agent.app.config.json');
        if (fs.existsSync(appManifestPath)) {
          const appManifest = JSON.parse(fs.readFileSync(appManifestPath, 'utf8'));
          assert.equal(manifest.appType, appManifest.app?.appType, `${manifestPath} appType must equal agent.app.config.json app.appType`);
        }
        assert.ok(manifest.routeNamespace.startsWith('app.demo.'));
        assert.ok(Array.isArray(manifest.features) && manifest.features.length >= 8);
        assert.ok(!(manifest.enabledByDefaultIn ?? []).includes('production'));
        const packageRoot = path.resolve(REPO_ROOT, manifest.packagePath);
        assert.ok(fs.existsSync(packageRoot), `${manifestPath} packagePath must exist`);
        assert.ok(fs.existsSync(path.join(packageRoot, 'README.md')));
        assert.ok(fs.existsSync(path.resolve(packageRoot, manifest.entry)), `${manifestPath} entry missing`);
        const ids = new Set();
        const routes = new Set();
        for (const feature of manifest.features) {
          assert.ok(feature.id && feature.title && feature.description);
          assert.ok(!ids.has(feature.id), `duplicate feature ${feature.id}`);
          ids.add(feature.id);
          assert.ok(feature.routeId.startsWith(`${manifest.routeNamespace}.`));
          assert.ok(!routes.has(feature.routeId), `duplicate route ${feature.routeId}`);
          routes.add(feature.routeId);
          assert.ok(Array.isArray(feature.sdkOperations) && feature.sdkOperations.length > 0);
          assert.ok(Array.isArray(feature.steps) && feature.steps.length > 0);
          assert.ok(fs.existsSync(path.resolve(packageRoot, feature.entry)), `feature entry missing for ${feature.id}`);
        }
      }
    }
  });

  it('PC and H5 apps lazy-mount the independent demo package route', () => {
    const pcRoutes = fs.readFileSync(path.join(REPO_ROOT, 'apps/sdkwork-im-pc/src/bootstrap/routes.tsx'), 'utf8');
    assert.match(pcRoutes, /import\('@sdkwork\/im-pc-demo'\)/);
    assert.match(pcRoutes, /path="\/demo\/\*"/);
    const h5App = fs.readFileSync(path.join(REPO_ROOT, 'apps/sdkwork-im-h5/src/App.tsx'), 'utf8');
    assert.match(h5App, /import\("@sdkwork\/im-h5-demo"\)/);
    assert.match(h5App, /path="\/demo\/\*"/);
  });
});
