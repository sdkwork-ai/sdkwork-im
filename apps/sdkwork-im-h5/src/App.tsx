import { lazy, Suspense } from "react";
import { HashRouter, Route } from "react-router-dom";
import { ImH5Shell, IM_APP_HOME_PATH } from "@sdkwork/im-h5-shell";

import { AuthGate } from "./AuthGate";
import { resolveConfiguredImH5ModuleIds } from "./bootstrap/composition";

export { IM_APP_HOME_PATH };

const DEMO_ROUTE_ENABLED = !/(^|\.)production$/u.test(String(import.meta.env.MODE ?? ""));
const DemoPage = DEMO_ROUTE_ENABLED
  ? lazy(() =>
    import("@sdkwork/im-h5-demo").then((module) => ({ default: module.DemoPage })),
  )
  : null;

export default function App() {
  const moduleIds = resolveConfiguredImH5ModuleIds();

  return (
    <HashRouter>
      <AuthGate>
        <ImH5Shell moduleIds={moduleIds}>
          {DEMO_ROUTE_ENABLED && DemoPage ? (
            <Route
              path="/demo/*"
              element={
                <Suspense fallback={null}>
                  <DemoPage />
                </Suspense>
              }
            />
          ) : null}
        </ImH5Shell>
      </AuthGate>
    </HashRouter>
  );
}
