use axum::Router;
use sdkwork_im_web_bootstrap::wrap_im_service_router_with_manifest;

use crate::manifest::route_manifest;

/// Wraps the IM Cloud Backend API router with the canonical SDKWork
/// interceptor pipeline and the route manifest.
pub fn wrap_router(router: Router) -> Router {
    wrap_im_service_router_with_manifest(router, route_manifest())
}
