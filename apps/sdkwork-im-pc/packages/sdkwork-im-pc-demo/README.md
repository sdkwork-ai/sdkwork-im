# @sdkwork/im-pc-demo

Independent PC data-transfer demo package for `sdkwork-im-pc`.

- Manifest: `demo.manifest.json`
- Route namespace: `app.demo.im-pc`
- Mounted route: `/demo` (lazy-loaded by `apps/sdkwork-im-pc/src/bootstrap/routes.tsx`)
- SDK boundary: consumes the app `@sdkwork/im-pc-core` `getImSdkClient()` instance; no raw HTTP or manual auth headers.

## Features

Each entry in `demo.manifest.json` maps to one runnable demo in `src/index.tsx`: direct channel, group channel,
broadcast channel, publish bytes/JSON, pull + ACK recovery, live subscribe/frames, chunked large publish, and
caller-scoped stats/pagination.

## Verification

```bash
node ../../../../scripts/dev/sdkwork-im-app-demos.test.mjs
```
