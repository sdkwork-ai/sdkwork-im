# @sdkwork/im-h5-demo

Independent H5 data-transfer demo package for `sdkwork-im-h5`.

- Manifest: `demo.manifest.json`
- Route namespace: `app.demo.im-h5`
- Mounted route: `#/demo` (lazy-loaded by `apps/sdkwork-im-h5/src/App.tsx`)
- SDK boundary: consumes the app `@sdkwork/im-h5-core` `getImSdkClient()` instance; no raw HTTP or manual auth headers.

## Features

Each entry in `demo.manifest.json` maps to one runnable demo in `src/index.tsx`: direct channel, group channel,
broadcast channel, publish bytes/JSON, pull + ACK recovery, live subscribe/frames, chunked large publish, and
caller-scoped stats/pagination.

## Verification

```bash
node ../../../../scripts/dev/sdkwork-im-app-demos.test.mjs
```
