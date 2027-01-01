import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

function readText(...segments) {
  return readFileSync(path.join(repoRoot, ...segments), 'utf8');
}

const productRuntimeText = readText('crates', 'sdkwork-api-product-runtime', 'src', 'lib.rs');
const gatewayAssemblyText = readText('crates', 'sdkwork-api-im-assembly', 'src', 'bootstrap.rs');
const standaloneGatewayText = readText(
  'crates',
  'sdkwork-api-im-standalone-gateway',
  'src',
  'main.rs',
);
const portalSnapshotsText = readText('crates', 'im-portal-snapshots', 'src', 'snapshots.rs');
const portalHandlersText = readText('services', 'portal-service', 'src', 'handlers.rs');
const securityServiceText = readText(
  'apps',
  'sdkwork-im-pc',
  'packages',
  'sdkwork-im-console-security',
  'src',
  'services',
  'SecurityService.ts',
);
const dashboardServiceText = readText(
  'apps',
  'sdkwork-im-pc',
  'packages',
  'sdkwork-im-console-dashboard',
  'src',
  'services',
  'DashboardService.ts',
);
const infraStatusServiceText = readText(
  'apps',
  'sdkwork-im-pc',
  'packages',
  'sdkwork-im-admin-infrastructure',
  'src',
  'services',
  'InfraStatusService.ts',
);
const deploymentIndex = JSON.parse(readText('etc', 'sdkwork.deployment.config.json'));
const cloudDevelopmentProfileText = readText('etc', 'topology', 'cloud.development.env');

assert.doesNotMatch(
  productRuntimeText,
  /fn portal_snapshot_json/u,
  'product-runtime must not retain the static portal_snapshot_json stub',
);
assert.match(
  productRuntimeText,
  /build_portal_snapshot_for_section/u,
  'product-runtime fallback must reuse im-portal-snapshots builders',
);
assert.match(
  gatewayAssemblyText,
  /sdkwork_routes_im_portal_app_api::gateway_mount/u,
  'gateway assembly must mount portal-service routes',
);
assert.doesNotMatch(
  standaloneGatewayText,
  /should_delegate_to_product_runtime/u,
  'standalone gateway must not retain the retired product-runtime proxy delegation layer',
);
assert.match(
  portalSnapshotsText,
  /"governance"\s*=>[\s\S]*unavailable_availability\("audit",\s*"audit sample was not supplied"\)/u,
  'portal governance must expose typed unavailable state when audit data is unavailable',
);
assert.doesNotMatch(
  portalSnapshotsText,
  /health_score|return -1;/u,
  'portal governance must not publish a synthetic health score sentinel',
);
assert.match(
  portalHandlersText,
  /finish_api_json/u,
  'portal handlers must serialize SdkWorkApiResponse through finish_api_json',
);
assert.match(
  portalHandlersText,
  /SdkWorkResourceData/u,
  'portal handlers must wrap payloads in SdkWorkResourceData.item',
);
assert.match(
  securityServiceText,
  /healthScore:\s*number \| null/u,
  'console security service must allow null health score when audit data is missing',
);
assert.match(
  dashboardServiceText,
  /const metrics: DashboardMetric\[\] = \[\][\s\S]*if \(realtimeMetrics\)[\s\S]*if \(conversationMetrics\)/u,
  'console dashboard must gate activity trends on portal metric availability',
);
assert.match(
  readText(
    'apps',
    'sdkwork-im-pc',
    'packages',
    'sdkwork-im-console-dashboard',
    'src',
    'ConsoleDashboard.tsx',
  ),
  /暂无可验证运行指标/u,
  'console dashboard UI must render empty activity state instead of fake zero bars',
);
assert.match(
  infraStatusServiceText,
  /realtimeWindowHealth/u,
  'admin infra status must expose realtime window health instead of redisHitRate',
);
assert.equal(
  deploymentIndex.profiles?.['cloud.development']?.config,
  'topology/cloud.development.env',
  'cloud development must resolve from the source etc deployment index',
);
// The cloud development profile is branded per OEM deployment (etc/oem/<oem>),
// so the assertion checks that both a server and a VITE build value consume
// the deployed platform gateway host (never a loopback fallback) and that the
// two stay aligned with each other.
const gatewayUrlMatch = /^SDKWORK_IM_PLATFORM_API_GATEWAY_HTTP_URL=(https:\/\/api-dev\.[a-z0-9.-]+)$/mu.exec(
  cloudDevelopmentProfileText,
);
assert.ok(
  gatewayUrlMatch,
  'cloud development must consume the deployed platform gateway without a loopback fallback',
);
assert.match(
  cloudDevelopmentProfileText,
  new RegExp(
    `^VITE_SDKWORK_IM_PLATFORM_API_GATEWAY_HTTP_URL=${gatewayUrlMatch[1].replaceAll('.', '\\.')}$`,
    'mu',
  ),
  'cloud development VITE gateway URL must match the server gateway URL',
);
const applicationBaseUrlMatch = /^SDKWORK_OEM_APPLICATION_BASE_URL=(https:\/\/[a-z0-9.-]+)$/mu.exec(
  cloudDevelopmentProfileText,
);
assert.ok(applicationBaseUrlMatch, 'cloud development must declare the OEM application base URL');
assert.match(
  cloudDevelopmentProfileText,
  new RegExp(
    `^SDKWORK_IM_APPLICATION_PUBLIC_HTTP_URL=${applicationBaseUrlMatch[1].replaceAll('.', '\\.')}$`,
    'mu',
  ),
  'cloud development application public URL must match the OEM application base URL',
);
const activeCloudDevelopmentProfileText = cloudDevelopmentProfileText
  .split(/\r?\n/u)
  .filter((line) => !line.trimStart().startsWith('#'))
  .filter((line) => !/^SDKWORK_LOCAL_/u.test(line.trim()))
  .filter((line) => !/^SDKWORK_CORS_ALLOWED_ORIGINS=/u.test(line.trim()))
  .join('\n');
assert.doesNotMatch(
  activeCloudDevelopmentProfileText,
  /(?:localhost|127\.0\.0\.1)/u,
  'cloud development source config must remain client-only and remote-bound outside the documented local debug override',
);
assert.doesNotMatch(
  cloudDevelopmentProfileText
    .split(/\r?\n/u)
    .filter((line) => /^VITE_/u.test(line.trim()))
    .join('\n'),
  /(?:localhost|127\.0\.0\.1)/u,
  'cloud development VITE build values must not contain loopback URLs',
);
assert.match(
  productRuntimeText,
  /portal_envelope_json/u,
  'product-runtime portal fallback must emit SdkWorkApiResponse { code, data.item, traceId }',
);
assert.match(
  readText('services', 'portal-service', 'src', 'openapi.rs'),
  /Sdkwork IM Portal Service API/u,
  'portal-service must export live OpenAPI for operational verification',
);

console.log('sdkwork-im portal alignment standard passed');
