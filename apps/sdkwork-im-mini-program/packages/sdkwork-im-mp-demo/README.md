# @sdkwork/im-mp-demo

Independent mini-program data-transfer demo package for `sdkwork-im-mini-program`.

- Manifest: `demo.manifest.json`
- Route namespace: `app.demo.im-mp`
- Entry: `src/index.ts`
- SDK boundary: demo services accept the injected `@sdkwork/im-mp-core` IM SDK client resolver; no raw HTTP or manual authentication headers belong in this package.

## Integration

Import `imMpDemoFeatures` and `createImMpDataTransferDemoService` from this package in the mini-program
bootstrap or a dedicated demo subpackage. The default release composition does not mount demo routes;
enable the demo package explicitly for development, test, staging, or demo builds per `APP_DEMO_SPEC.md`.

## Verification

```bash
node ../../../../scripts/dev/sdkwork-im-app-demos.test.mjs
node --test ../../tests/mini-program-demo-service.test.mjs
```
