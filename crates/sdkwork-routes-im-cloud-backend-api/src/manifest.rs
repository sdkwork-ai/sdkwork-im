//! IM Cloud Backend API route inventory.
//!
//! All routes are protected by the SDKWork IAM dual-token context. The login
//! scope (TENANT or ORGANIZATION) is resolved by the IAM pipeline; handlers
//! project it into the IM Cloud administration scope.

use sdkwork_web_contract::{HttpMethod, HttpRoute};
use sdkwork_web_core::HttpRouteManifest;

use crate::paths;

pub const API_SURFACE: &str = "backend-api";

const CONTROL_READ: &str = "control.read";
const CONTROL_WRITE: &str = "control.write";

const fn route(
    method: HttpMethod,
    path: &'static str,
    operation_id: &'static str,
) -> HttpRoute {
    HttpRoute::dual_token(method, path, "cloud", operation_id)
}

pub const ROUTES: &[HttpRoute] = &[
    route(HttpMethod::Get, paths::APPLICATIONS, "cloudBackend.applications.list"),
    route(HttpMethod::Post, paths::APPLICATIONS, "cloudBackend.applications.create"),
    route(HttpMethod::Get, paths::APPLICATION, "cloudBackend.applications.retrieve"),
    route(HttpMethod::Patch, paths::APPLICATION, "cloudBackend.applications.update"),
    route(HttpMethod::Get, paths::ENVIRONMENTS, "cloudBackend.environments.list"),
    route(HttpMethod::Get, paths::CREDENTIALS, "cloudBackend.credentials.list"),
    route(HttpMethod::Post, paths::CREDENTIALS, "cloudBackend.credentials.create"),
    route(
        HttpMethod::Post,
        paths::CREDENTIAL_REVOKE,
        "cloudBackend.credentials.revoke",
    ),
    route(
        HttpMethod::Post,
        paths::CREDENTIAL_ROTATE,
        "cloudBackend.credentials.rotate",
    ),
    route(HttpMethod::Get, paths::USERS, "cloudBackend.users.list"),
    route(HttpMethod::Post, paths::USERS, "cloudBackend.users.create"),
    route(HttpMethod::Get, paths::USER, "cloudBackend.users.retrieve"),
    route(HttpMethod::Patch, paths::USER, "cloudBackend.users.update"),
    route(HttpMethod::Get, paths::USAGE, "cloudBackend.usage.retrieve"),
];

pub fn route_manifest() -> HttpRouteManifest {
    // IM Cloud console management is a privileged control surface. Require the
    // same control-plane permission scope as the console route guard and the
    // other backend management modules (control.read for reads, control.write
    // for mutations) so the backend API cannot be called by an arbitrary
    // tenant member who bypasses the frontend guard.
    let routes = ROUTES
        .iter()
        .map(|route| {
            let permission = if route.method == HttpMethod::Get {
                CONTROL_READ
            } else {
                CONTROL_WRITE
            };
            route.with_required_permission(permission)
        })
        .collect::<Vec<_>>();
    HttpRouteManifest::new(&routes)
}
