#!/usr/bin/env node
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const appRoot = path.join(repoRoot, 'apps', 'sdkwork-im-flutter-mobile');
const coreRoot = path.join(appRoot, 'packages', 'sdkwork_im_flutter_mobile_core');
const chatRoot = path.join(appRoot, 'packages', 'sdkwork_im_flutter_mobile_chat');

function read(relativePath) {
  return fs.readFileSync(path.join(appRoot, relativePath), 'utf8');
}

function readCore(relativePath) {
  return fs.readFileSync(path.join(coreRoot, relativePath), 'utf8');
}

function readChat(relativePath) {
  return fs.readFileSync(path.join(chatRoot, relativePath), 'utf8');
}

const corePubspec = readCore('pubspec.yaml');
const chatPubspec = readChat('pubspec.yaml');
const imSdkClientSource = readCore('lib/src/im_sdk_client.dart');
const sdkClientsBootstrap = read('lib/bootstrap/sdk_clients.dart');
const chatUploadSource = readChat('lib/src/services/chat_media_upload_service.dart');
const uploadDeclarationSource = readChat('lib/src/upload_declaration.dart');
const uploadDeclarationSpec = JSON.parse(read('specs/upload.declaration.json'));
const componentSpec = JSON.parse(
  fs.readFileSync(path.join(repoRoot, 'specs', 'component.spec.json'), 'utf8'),
);

assert.match(
  corePubspec,
  /sdkwork_common_flutter/u,
  'Flutter core must depend on sdkwork_common_flutter for shared envelope helpers.',
);

// Chat media uploads must compose the generated Drive App SDK and the composed
// uploader instead of re-implementing the Drive HTTP protocol (DRIVE_SPEC.md
// sections 8.1, 9 and 18.3).
assert.match(
  chatPubspec,
  /sdkwork_drive_app_sdk_generated_flutter/u,
  'Flutter chat must depend on the generated Drive App SDK package.',
);

assert.match(
  chatPubspec,
  /drive_uploader_composed/u,
  'Flutter chat must depend on the composed Drive uploader package.',
);

assert.match(
  chatPubspec,
  /drive_upload_image_composed/u,
  'Flutter chat must depend on the composed Drive image upload package.',
);

assert.match(
  chatUploadSource,
  /DriveAppClient\.withBaseUrl/u,
  'Flutter chat media upload service must build the generated DriveAppClient.',
);

assert.match(
  chatUploadSource,
  /DriveUploaderImageService/u,
  'Flutter chat media upload must use the composed DriveUploaderImageService.',
);

assert.match(
  chatUploadSource,
  /DriveUploadImageDeclaration/u,
  'Flutter chat media upload must supply a DriveUploadImageDeclaration.',
);

assert.match(
  chatUploadSource,
  /DriveUploadImageProfile\.image/u,
  'Flutter chat media upload must upload through the image upload profile.',
);

assert.match(
  chatUploadSource,
  /client\.uploader/u,
  'Flutter chat media upload must hand upload transport to DriveUploaderClient.',
);

assert.doesNotMatch(
  chatUploadSource,
  /drive\/uploader\/uploads|drive\/download-grants/u,
  'Flutter chat media upload must not re-implement Drive HTTP routes.',
);

assert.doesNotMatch(
  chatUploadSource,
  /Authorization|Access-Token/u,
  'Flutter chat media upload must not assemble manual credential headers.',
);

assert.doesNotMatch(
  chatUploadSource,
  /x-sdkwork-tenant-id|x-sdkwork-organization-id|x-sdkwork-user-id|x-sdkwork-actor-id/u,
  'Flutter chat media upload must not assemble manual AppContext scope headers; tokens resolve scope server-side.',
);

assert.doesNotMatch(
  imSdkClientSource,
  /x-sdkwork-tenant-id|x-sdkwork-organization-id|x-sdkwork-user-id|x-sdkwork-actor-id/u,
  'Flutter IM SDK client must not assemble manual AppContext scope headers; tokens resolve scope server-side.',
);

assert.doesNotMatch(
  sdkClientsBootstrap,
  /createImSdkClient\([\s\S]*tenantId:/u,
  'Flutter SDK bootstrap must not pass tenant scope into createImSdkClient.',
);

assert.doesNotMatch(
  chatUploadSource,
  /sdkwork_im_flutter_mobile_core\/src\//u,
  'Flutter chat media upload must consume sdkwork_im_flutter_mobile_core public exports, not src implementation imports.',
);

// The upload declaration is the single authority for Drive upload binding;
// the Dart constants must mirror specs/upload.declaration.json exactly.
const declared = uploadDeclarationSpec.declarations?.[0];
assert.ok(declared, 'specs/upload.declaration.json must declare one chat image upload binding.');

for (const field of [
  'appResourceType',
  'appResourceIdKind',
  'scene',
  'source',
  'uploadProfileCode',
  'retention',
  'purpose',
]) {
  const escaped = declared[field].replace(/[.*+?^${}()|[\]\\]/gu, '\\$&');
  assert.match(
    uploadDeclarationSource,
    new RegExp(`static const String ${field} =\\s*\\n?\\s*'${escaped}';`, 'u'),
    `upload_declaration.dart ${field} must match specs/upload.declaration.json.`,
  );
}

assert.match(
  chatUploadSource,
  /ImFlutterChatImageUpload\.appResourceType/u,
  'Flutter chat media upload must bind appResourceType from the upload declaration.',
);

assert.match(
  chatUploadSource,
  /ImFlutterChatImageUpload\.scene/u,
  'Flutter chat media upload must bind scene from the upload declaration.',
);

assert.match(
  chatUploadSource,
  /ImFlutterChatImageUpload\.source/u,
  'Flutter chat media upload must bind source from the upload declaration.',
);

assert.doesNotMatch(
  chatUploadSource,
  /scene:\s*'im'/u,
  'Flutter chat media upload must use the declared chat-message-media scene, not the reserved im scene.',
);

const dependencySurface = componentSpec.contracts?.dependencyApiSurfaces?.find(
  (surface) => surface.apiAuthority === 'sdkwork-drive-app-api',
);
assert.ok(
  dependencySurface,
  'component.spec.json must declare sdkwork-drive-app-api dependency surface.',
);

const coreBarrel = readCore('lib/sdkwork_im_flutter_mobile_core.dart');
const coreHasDriveDir = fs.existsSync(path.join(coreRoot, 'lib', 'src', 'drive'));
assert.equal(
  coreHasDriveDir,
  false,
  'Flutter core must not own a hand-rolled drive client directory; Drive composition lives in the chat package.',
);
assert.doesNotMatch(
  coreBarrel,
  /drive_app_sdk_client/u,
  'Flutter core barrel must not export a hand-rolled drive SDK client.',
);

process.stdout.write('sdkwork-im Flutter drive standard passed\n');
